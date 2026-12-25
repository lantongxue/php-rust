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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut zend_flf_functions: *mut *mut zend_function;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_compare(
        ht1: *mut HashTable,
        ht2: *mut HashTable,
        compar: compare_func_t,
        ordered: bool,
    ) -> ::core::ffi::c_int;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_is_identical(op1: *const zval, op2: *const zval) -> bool;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn zend_dval_to_lval_slow(d: ::core::ffi::c_double) -> zend_long;
    fn increment_function(op1: *mut zval) -> zend_result;
    fn decrement_function(op2: *mut zval) -> zend_result;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_compare(op1: *mut zval, op2: *mut zval) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_clear_exception();
    fn zend_ssa_unlink_use_chain(
        ssa: *mut zend_ssa,
        op: ::core::ffi::c_int,
        var: ::core::ffi::c_int,
    );
    fn zend_ssa_remove_instr(ssa: *mut zend_ssa, opline: *mut zend_op, ssa_op: *mut zend_ssa_op);
    fn zend_ssa_remove_phi(ssa: *mut zend_ssa, phi: *mut zend_ssa_phi);
    fn zend_ssa_rename_var_uses(
        ssa: *mut zend_ssa,
        old_var: ::core::ffi::c_int,
        new_var: ::core::ffi::c_int,
        update_types: bool,
    );
    fn zend_dump_var(op_array: *const zend_op_array, var_type: uint8_t, var_num: uint32_t);
    fn zend_dump_op_array_name(op_array: *const zend_op_array);
    fn zend_dump_const(zv: *const zval);
    fn zend_dump_ht(ht: *mut HashTable);
    fn zend_may_throw(
        opline: *const zend_op,
        ssa_op: *const zend_ssa_op,
        op_array: *const zend_op_array,
        ssa: *const zend_ssa,
    ) -> bool;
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
    fn zend_optimizer_update_op2_const(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        val: *mut zval,
    ) -> bool;
    fn scdf_init(
        ctx: *mut zend_optimizer_ctx,
        scdf: *mut scdf_ctx,
        op_array: *mut zend_op_array,
        ssa: *mut zend_ssa,
    );
    fn scdf_solve(scdf: *mut scdf_ctx, name: *const ::core::ffi::c_char);
    fn scdf_remove_unreachable_blocks(scdf: *mut scdf_ctx) -> uint32_t;
    fn scdf_mark_edge_feasible(
        scdf: *mut scdf_ctx,
        from: ::core::ffi::c_int,
        to: ::core::ffi::c_int,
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
pub type _zend_ssa_escape_state = ::core::ffi::c_uint;
pub const ESCAPE_STATE_GLOBAL_ESCAPE: _zend_ssa_escape_state = 3;
pub const ESCAPE_STATE_FUNCTION_ESCAPE: _zend_ssa_escape_state = 2;
pub const ESCAPE_STATE_NO_ESCAPE: _zend_ssa_escape_state = 1;
pub const ESCAPE_STATE_UNKNOWN: _zend_ssa_escape_state = 0;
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

// Hand-written bitfield accessors (round 10): no_val is bit 0,
// alias is bits 2..=3, escape_state is bits 4..=5 of the storage
// byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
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

// Hand-written bitfield accessor (round 10): has_range is bit 0
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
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
pub type sccp_ctx = _sccp_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sccp_ctx {
    pub scdf: scdf_ctx,
    pub call_map: *mut *mut zend_call_info,
    pub values: *mut zval,
    pub top: zval,
    pub bot: zval,
}
pub type scdf_ctx = _scdf_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _scdf_ctx {
    pub op_array: *mut zend_op_array,
    pub ssa: *mut zend_ssa,
    pub instr_worklist: zend_bitset,
    pub phi_var_worklist: zend_bitset,
    pub block_worklist: zend_bitset,
    pub executable_blocks: zend_bitset,
    pub feasible_edges: zend_bitset,
    pub instr_worklist_len: uint32_t,
    pub phi_var_worklist_len: uint32_t,
    pub block_worklist_len: uint32_t,
    pub handlers: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub visit_instr:
        Option<unsafe extern "C" fn(*mut _scdf_ctx, *mut zend_op, *mut zend_ssa_op) -> ()>,
    pub visit_phi: Option<unsafe extern "C" fn(*mut _scdf_ctx, *mut zend_ssa_phi) -> ()>,
    pub mark_feasible_successors: Option<
        unsafe extern "C" fn(
            *mut _scdf_ctx,
            ::core::ffi::c_int,
            *mut zend_basic_block,
            *mut zend_op,
            *mut zend_ssa_op,
        ) -> (),
    >,
}
pub type zend_bitset = *mut zend_ulong;
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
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
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_COMPILE_TIME_EVAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_SHORT_CIRCUITING_CHAIN_MASK: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const ZEND_SHORT_CIRCUITING_CHAIN_EXPR: uint32_t = 0 as uint32_t;
pub const ZEND_SHORT_CIRCUITING_CHAIN_ISSET: uint32_t = 1 as uint32_t;
pub const ZEND_SHORT_CIRCUITING_CHAIN_EMPTY: uint32_t = 2 as uint32_t;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_ISEMPTY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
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
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47 as ::core::ffi::c_int;
pub const ZEND_CASE: ::core::ffi::c_int = 48;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_BOOL: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54 as ::core::ffi::c_int;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55 as ::core::ffi::c_int;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_NEW: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73;
pub const ZEND_UNSET_DIM: ::core::ffi::c_int = 75;
pub const ZEND_UNSET_OBJ: ::core::ffi::c_int = 76;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77 as ::core::ffi::c_int;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_R: ::core::ffi::c_int = 81;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84;
pub const ZEND_FETCH_OBJ_W: ::core::ffi::c_int = 85;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87;
pub const ZEND_FETCH_OBJ_RW: ::core::ffi::c_int = 88;
pub const ZEND_FETCH_DIM_IS: ::core::ffi::c_int = 90;
pub const ZEND_FETCH_OBJ_IS: ::core::ffi::c_int = 91;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93;
pub const ZEND_FETCH_OBJ_FUNC_ARG: ::core::ffi::c_int = 94;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96;
pub const ZEND_FETCH_OBJ_UNSET: ::core::ffi::c_int = 97;
pub const ZEND_FETCH_LIST_R: ::core::ffi::c_int = 98 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_FETCH_CLASS: ::core::ffi::c_int = 109 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117 as ::core::ffi::c_int;
pub const ZEND_SEND_ARRAY: ::core::ffi::c_int = 119;
pub const ZEND_SEND_USER: ::core::ffi::c_int = 120;
pub const ZEND_STRLEN: ::core::ffi::c_int = 121;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125 as ::core::ffi::c_int;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129 as ::core::ffi::c_int;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137;
pub const ZEND_INSTANCEOF: ::core::ffi::c_int = 138;
pub const ZEND_MAKE_REF: ::core::ffi::c_int = 140;
pub const ZEND_DECLARE_CLASS_DELAYED: ::core::ffi::c_int = 145;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_PROP_OBJ: ::core::ffi::c_int = 148;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152 as ::core::ffi::c_int;
pub const ZEND_UNSET_CV: ::core::ffi::c_int = 153 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_CV: ::core::ffi::c_int = 154;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_YIELD: ::core::ffi::c_int = 160;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_YIELD_FROM: ::core::ffi::c_int = 166;
pub const ZEND_COPY_TMP: ::core::ffi::c_int = 167;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169 as ::core::ffi::c_int;
pub const ZEND_BIND_LEXICAL: ::core::ffi::c_int = 182;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183 as ::core::ffi::c_int;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_IN_ARRAY: ::core::ffi::c_int = 189;
pub const ZEND_COUNT: ::core::ffi::c_int = 190;
pub const ZEND_ARRAY_KEY_EXISTS: ::core::ffi::c_int = 194;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198 as ::core::ffi::c_int;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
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
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(mut ht: *const HashTable, mut h: zend_ulong) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_update(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_del(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> zend_result {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_del(ht, idx);
    } else {
        return zend_hash_del(ht, key);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_find(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_find(ht, idx);
    } else {
        return zend_hash_find(ht, key);
    };
}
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
unsafe extern "C" fn zend_dval_to_lval_silent(mut d: ::core::ffi::c_double) -> zend_long {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    php_zend_numeric_core::dval_to_lval_silent(d)
}
#[inline(always)]
unsafe extern "C" fn zend_is_long_compatible(
    mut d: ::core::ffi::c_double,
    mut l: zend_long,
) -> bool {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    php_zend_numeric_core::is_long_compatible(d, l)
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
pub const ZEND_DUMP_SCCP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _zend_ssa_remove_def(mut var: *mut zend_ssa_var) {
    (*var).definition = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_remove_result_def(
    mut ssa: *mut zend_ssa,
    mut ssa_op: *mut zend_ssa_op,
) {
    let mut var: *mut zend_ssa_var =
        (*ssa).vars.offset((*ssa_op).result_def as isize) as *mut zend_ssa_var;
    _zend_ssa_remove_def(var);
    (*ssa_op).result_def = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_remove_op1_def(mut ssa: *mut zend_ssa, mut ssa_op: *mut zend_ssa_op) {
    let mut var: *mut zend_ssa_var =
        (*ssa).vars.offset((*ssa_op).op1_def as isize) as *mut zend_ssa_var;
    _zend_ssa_remove_def(var);
    (*ssa_op).op1_def = -(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_next_use(
    mut ssa_op: *const zend_ssa_op,
    mut var: ::core::ffi::c_int,
    mut use_0: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    ssa_op = ssa_op.offset(use_0 as isize);
    if (*ssa_op).op1_use == var {
        return (*ssa_op).op1_use_chain;
    } else if (*ssa_op).op2_use == var {
        return (*ssa_op).op2_use_chain;
    } else {
        return (*ssa_op).res_use_chain;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_ssa_next_use_phi(
    mut ssa: *const zend_ssa,
    mut var: ::core::ffi::c_int,
    mut p: *const zend_ssa_phi,
) -> *mut zend_ssa_phi {
    if (*p).pi >= 0 as ::core::ffi::c_int {
        return *(*p).use_chains.offset(0 as ::core::ffi::c_int as isize);
    } else {
        let mut j: ::core::ffi::c_int = 0;
        j = 0 as ::core::ffi::c_int;
        while j < (*(*ssa).cfg.blocks.offset((*p).block as isize)).predecessors_count {
            if *(*p).sources.offset(j as isize) == var {
                return *(*p).use_chains.offset(j as isize);
            }
            j += 1;
        }
    }
    return ::core::ptr::null_mut::<zend_ssa_phi>();
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const TOP: uint8_t = -(1 as ::core::ffi::c_int) as uint8_t;
pub const BOT: uint8_t = -(2 as ::core::ffi::c_int) as uint8_t;
pub const PARTIAL_ARRAY: ::core::ffi::c_int = 253 as ::core::ffi::c_int;
pub const PARTIAL_OBJECT: ::core::ffi::c_int = 252 as ::core::ffi::c_int;
unsafe extern "C" fn scp_dump_value(mut zv: *mut zval) {
    if zval_get_type(zv) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
        fprintf(stderr, b" top\0" as *const u8 as *const ::core::ffi::c_char);
    } else if zval_get_type(zv) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
        fprintf(stderr, b" bot\0" as *const u8 as *const ::core::ffi::c_char);
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY
        || zval_get_type(zv) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
    {
        fprintf(
            stderr,
            b" %s[\0" as *const u8 as *const ::core::ffi::c_char,
            if zval_get_type(zv) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            {
                b"partial \0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        zend_dump_ht((*zv).value.arr as *mut HashTable);
        fprintf(stderr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
    } else if zval_get_type(zv) as ::core::ffi::c_int
        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
    {
        fprintf(stderr, b" {\0" as *const u8 as *const ::core::ffi::c_char);
        zend_dump_ht((*zv).value.arr as *mut HashTable);
        fprintf(stderr, b"}\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        zend_dump_const(zv);
    };
}
unsafe extern "C" fn empty_partial_array(mut zv: *mut zval) {
    (*zv).u1.type_info = (PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT) as uint32_t;
    (*zv).value.arr = (if 0 != 0 {
        if 8 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(8 as uint32_t)
        }
    } else {
        _zend_new_array(8 as uint32_t)
    }) as *mut zend_array;
}
unsafe extern "C" fn dup_partial_array(mut dst: *mut zval, mut src: *const zval) {
    (*dst).u1.type_info = (PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT) as uint32_t;
    (*dst).value.arr = zend_array_dup((*src).value.arr) as *mut zend_array;
}
unsafe extern "C" fn empty_partial_object(mut zv: *mut zval) {
    (*zv).u1.type_info = (PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
        | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT) as uint32_t;
    (*zv).value.arr = (if 0 != 0 {
        if 8 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(8 as uint32_t)
        }
    } else {
        _zend_new_array(8 as uint32_t)
    }) as *mut zend_array;
}
unsafe extern "C" fn dup_partial_object(mut dst: *mut zval, mut src: *const zval) {
    (*dst).u1.type_info = (PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
        | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT) as uint32_t;
    (*dst).value.arr = zend_array_dup((*src).value.arr) as *mut zend_array;
}
#[inline]
unsafe extern "C" fn value_known(mut zv: *mut zval) -> bool {
    return !(zval_get_type(zv) as ::core::ffi::c_int == TOP as ::core::ffi::c_int)
        && !(zval_get_type(zv) as ::core::ffi::c_int == BOT as ::core::ffi::c_int);
}
unsafe extern "C" fn set_value(
    mut scdf: *mut scdf_ctx,
    mut ctx: *mut sccp_ctx,
    mut var: ::core::ffi::c_int,
    mut new: *const zval,
) {
    let mut value: *mut zval = (*ctx).values.offset(var as isize) as *mut zval;
    if zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
        || zval_get_type(new) as ::core::ffi::c_int == TOP as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(value) as ::core::ffi::c_int == TOP as ::core::ffi::c_int
        || zval_get_type(new) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(value as *mut zval);
        let mut _z1: *mut zval = value;
        let mut _z2: *const zval = new;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        scdf_add_to_worklist(scdf, var);
        return;
    }
    if zval_get_type(new) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        || zval_get_type(new) as ::core::ffi::c_int
            == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
    {
        if zval_get_type(value) as ::core::ffi::c_int != zval_get_type(new) as ::core::ffi::c_int
            || zend_hash_num_elements((*new).value.arr)
                != zend_hash_num_elements((*value).value.arr)
        {
            zval_ptr_dtor_nogc(value as *mut zval);
            let mut _z1_0: *mut zval = value;
            let mut _z2_0: *const zval = new;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
            scdf_add_to_worklist(scdf, var);
        }
        return;
    }
}
unsafe extern "C" fn get_op1_value(
    mut ctx: *mut sccp_ctx,
    mut opline: *mut zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> *mut zval {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        return (*(*ctx).scdf.op_array)
            .literals
            .offset((*opline).op1.constant as isize);
    } else if (*ssa_op).op1_use != -(1 as ::core::ffi::c_int) {
        return (*ctx).values.offset((*ssa_op).op1_use as isize) as *mut zval;
    } else {
        return ::core::ptr::null_mut::<zval>();
    };
}
unsafe extern "C" fn get_op2_value(
    mut ctx: *mut sccp_ctx,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> *mut zval {
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        return (*(*ctx).scdf.op_array)
            .literals
            .offset((*opline).op2.constant as isize);
    } else if (*ssa_op).op2_use != -(1 as ::core::ffi::c_int) {
        return (*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval;
    } else {
        return ::core::ptr::null_mut::<zval>();
    };
}
unsafe extern "C" fn can_replace_op1(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> bool {
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_PRE_INC
        | ZEND_PRE_DEC
        | ZEND_PRE_INC_OBJ
        | ZEND_PRE_DEC_OBJ
        | ZEND_POST_INC
        | ZEND_POST_DEC
        | ZEND_POST_INC_OBJ
        | ZEND_POST_DEC_OBJ
        | ZEND_ASSIGN
        | ZEND_ASSIGN_REF
        | ZEND_ASSIGN_DIM
        | ZEND_ASSIGN_OBJ
        | ZEND_ASSIGN_OBJ_REF
        | ZEND_ASSIGN_OP
        | ZEND_ASSIGN_DIM_OP
        | ZEND_ASSIGN_OBJ_OP
        | ZEND_ASSIGN_STATIC_PROP_OP
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_OBJ_W
        | ZEND_FETCH_OBJ_RW
        | ZEND_FETCH_OBJ_UNSET
        | ZEND_FETCH_OBJ_FUNC_ARG
        | ZEND_FETCH_LIST_W
        | ZEND_UNSET_DIM
        | ZEND_UNSET_OBJ
        | ZEND_SEND_REF
        | ZEND_SEND_VAR_EX
        | ZEND_SEND_FUNC_ARG
        | ZEND_SEND_UNPACK
        | ZEND_SEND_ARRAY
        | ZEND_SEND_USER
        | ZEND_FE_RESET_RW => return 0 as ::core::ffi::c_int != 0,
        ZEND_ROPE_ADD
        | ZEND_ROPE_END
        | ZEND_BIND_STATIC
        | ZEND_BIND_INIT_STATIC_OR_JMP
        | ZEND_BIND_GLOBAL
        | ZEND_MAKE_REF
        | ZEND_UNSET_CV
        | ZEND_ISSET_ISEMPTY_CV => return 0 as ::core::ffi::c_int != 0,
        ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT => {
            return crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t);
        }
        ZEND_YIELD => {
            return crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t);
        }
        ZEND_VERIFY_RETURN_TYPE => return 0 as ::core::ffi::c_int != 0,
        ZEND_OP_DATA => {
            return (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                as ::core::ffi::c_int
                != ZEND_ASSIGN_OBJ_REF
                && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                    as ::core::ffi::c_int
                    != ZEND_ASSIGN_STATIC_PROP_REF;
        }
        _ => {
            if (*ssa_op).op1_def != -(1 as ::core::ffi::c_int) {
                unreachable!();
            }
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn can_replace_op2(
    mut op_array: *const zend_op_array,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) -> bool {
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_DECLARE_CLASS_DELAYED | ZEND_BIND_LEXICAL | ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            return 0 as ::core::ffi::c_int != 0
        }
        _ => {}
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn try_replace_op1(
    mut ctx: *mut sccp_ctx,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
    mut var: ::core::ffi::c_int,
    mut value: *mut zval,
) -> bool {
    if (*ssa_op).op1_use == var
        && crate::zend_type_core::value_is_nonzero(can_replace_op1((*ctx).scdf.op_array, opline, ssa_op) as ::core::ffi::c_int)
    {
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut zv;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        if zend_optimizer_update_op1_const((*ctx).scdf.op_array, opline, &raw mut zv) {
            return 1 as ::core::ffi::c_int != 0;
        }
        zval_ptr_dtor_nogc(&raw mut zv);
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn try_replace_op2(
    mut ctx: *mut sccp_ctx,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
    mut var: ::core::ffi::c_int,
    mut value: *mut zval,
) -> bool {
    if (*ssa_op).op2_use == var
        && crate::zend_type_core::value_is_nonzero(can_replace_op2((*ctx).scdf.op_array, opline, ssa_op) as ::core::ffi::c_int)
    {
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut zv;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        if zend_optimizer_update_op2_const((*ctx).scdf.op_array, opline, &raw mut zv) {
            return 1 as ::core::ffi::c_int != 0;
        }
        zval_ptr_dtor_nogc(&raw mut zv);
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn ct_eval_binary_op(
    mut result: *mut zval,
    mut binop: uint8_t,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        || zval_get_type(op2) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
    {
        return FAILURE;
    }
    return zend_optimizer_eval_binary_op(result, binop, op1, op2);
}
#[inline]
unsafe extern "C" fn ct_eval_bool_cast(mut result: *mut zval, mut op: *mut zval) -> zend_result {
    if zval_get_type(op) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int {
        if zend_hash_num_elements((*op).value.arr) == 0 as uint32_t {
            return FAILURE;
        }
        (*result).u1.type_info = IS_TRUE as uint32_t;
        return SUCCESS;
    }
    if zval_get_type(op) as ::core::ffi::c_int == IS_DOUBLE && crate::zend_type_core::value_is_nonzero((*op).value.dval.is_nan() as i32)
    {
        return FAILURE;
    }
    (*result).u1.type_info = (if crate::zend_type_core::value_is_nonzero(zend_is_true(op) as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn zval_to_string_offset(
    mut result: *mut zend_long,
    mut op: *mut zval,
) -> zend_result {
    match zval_get_type(op) as ::core::ffi::c_int {
        IS_LONG => {
            *result = (*op).value.lval;
            return SUCCESS;
        }
        IS_STRING => {
            if IS_LONG
                == is_numeric_string(
                    &raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*op).value.str_0).len,
                    result,
                    ::core::ptr::null_mut::<::core::ffi::c_double>(),
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int
            {
                return SUCCESS;
            }
            return FAILURE;
        }
        _ => return FAILURE,
    };
}
#[inline]
unsafe extern "C" fn fetch_array_elem(
    mut result: *mut *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    match zval_get_type(op2) as ::core::ffi::c_int {
        IS_NULL => return FAILURE,
        IS_FALSE => {
            *result = zend_hash_index_find((*op1).value.arr, 0 as zend_ulong) as *mut zval;
            return SUCCESS;
        }
        IS_TRUE => {
            *result = zend_hash_index_find((*op1).value.arr, 1 as zend_ulong) as *mut zval;
            return SUCCESS;
        }
        IS_LONG => {
            *result = zend_hash_index_find((*op1).value.arr, (*op2).value.lval as zend_ulong)
                as *mut zval;
            return SUCCESS;
        }
        IS_DOUBLE => {
            let mut lval: zend_long = zend_dval_to_lval_silent((*op2).value.dval);
            if !zend_is_long_compatible((*op2).value.dval, lval) {
                return FAILURE;
            }
            *result = zend_hash_index_find((*op1).value.arr, lval as zend_ulong) as *mut zval;
            return SUCCESS;
        }
        IS_STRING => {
            *result = zend_symtable_find((*op1).value.arr, (*op2).value.str_0 as *mut zend_string)
                as *mut zval;
            return SUCCESS;
        }
        _ => return FAILURE,
    };
}
#[inline]
unsafe extern "C" fn ct_eval_fetch_dim(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
    mut support_strings: ::core::ffi::c_int,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY
        || zval_get_type(op1) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
    {
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        if fetch_array_elem(&raw mut value, op1, op2) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
            && crate::zend_type_core::ptr_is_present(value.is_null())
            && !(zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int)
        {
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            return SUCCESS;
        }
    } else if crate::zend_type_core::value_is_nonzero(support_strings) && zval_get_type(op1) as ::core::ffi::c_int == IS_STRING {
        let mut index: zend_long = 0;
        if zval_to_string_offset(&raw mut index, op2) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
        if crate::zend_type_core::value_is_nonnegative(index) && (index as size_t) < (*(*op1).value.str_0).len {
            let mut __z: *mut zval = result;
            let mut __s: *mut zend_string = zend_string_init(
                (&raw mut (*(*op1).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(index as isize) as *mut ::core::ffi::c_char,
                1 as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            return SUCCESS;
        }
    }
    return FAILURE;
}
#[inline]
unsafe extern "C" fn ct_eval_isset_isempty(
    mut result: *mut zval,
    mut extended_value: uint32_t,
    mut op1: *mut zval,
) -> zend_result {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::flags_are_clear(extended_value, ZEND_ISEMPTY as uint32_t) {
        (*result).u1.type_info = (if crate::zend_type_core::ptr_is_present(op1.is_null())
            && crate::zend_type_core::value_is_not_one(zval_get_type(op1) as ::core::ffi::c_int)
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return SUCCESS;
    } else if crate::zend_type_core::ptr_is_absent(op1.is_null()) {
        (*result).u1.type_info = IS_TRUE as uint32_t;
        return SUCCESS;
    } else if ct_eval_bool_cast(&raw mut zv, op1) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        (*result).u1.type_info =
            (if zval_get_type(&raw mut zv) as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        return SUCCESS;
    } else {
        return FAILURE;
    };
}
#[inline]
unsafe extern "C" fn ct_eval_isset_dim(
    mut result: *mut zval,
    mut extended_value: uint32_t,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY
        || zval_get_type(op1) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
    {
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        if fetch_array_elem(&raw mut value, op1, op2) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
        if zval_get_type(op1) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            && (crate::zend_type_core::ptr_is_absent(value.is_null())
                || zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int)
        {
            return FAILURE;
        }
        return ct_eval_isset_isempty(result, extended_value, value);
    } else if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING {
        return FAILURE;
    } else if zval_get_type(op1) as ::core::ffi::c_int
        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
    {
        return FAILURE;
    } else {
        (*result).u1.type_info = (if extended_value
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return SUCCESS;
    };
}
#[inline]
unsafe extern "C" fn ct_eval_del_array_elem(
    mut result: *mut zval,
    mut key: *const zval,
) -> zend_result {
    match zval_get_type(key) as ::core::ffi::c_int {
        IS_NULL => {
            zend_hash_del((*result).value.arr as *mut HashTable, zend_empty_string);
        }
        IS_FALSE => {
            zend_hash_index_del((*result).value.arr as *mut HashTable, 0 as zend_ulong);
        }
        IS_TRUE => {
            zend_hash_index_del((*result).value.arr as *mut HashTable, 1 as zend_ulong);
        }
        IS_LONG => {
            zend_hash_index_del(
                (*result).value.arr as *mut HashTable,
                (*key).value.lval as zend_ulong,
            );
        }
        IS_DOUBLE => {
            let mut lval: zend_long = zend_dval_to_lval_silent((*key).value.dval);
            if !zend_is_long_compatible((*key).value.dval, lval) {
                return FAILURE;
            }
            zend_hash_index_del((*result).value.arr as *mut HashTable, lval as zend_ulong);
        }
        IS_STRING => {
            zend_symtable_del(
                (*result).value.arr as *mut HashTable,
                (*key).value.str_0 as *mut zend_string,
            );
        }
        _ => return FAILURE,
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_add_array_elem(
    mut result: *mut zval,
    mut value: *mut zval,
    mut key: *const zval,
) -> zend_result {
    if crate::zend_type_core::ptr_is_absent(key.is_null()) {
        let mut __zv: *mut zval = result;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        value =
            zend_hash_next_index_insert((*result).value.arr as *mut HashTable, value as *mut zval)
                as *mut zval;
        if crate::zend_type_core::ptr_is_present(value.is_null()) {
            let mut _pz: *mut zval = value;
            if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            return SUCCESS;
        }
        return FAILURE;
    }
    match zval_get_type(key) as ::core::ffi::c_int {
        IS_NULL => {
            let mut __zv_0: *mut zval = result;
            let mut _arr_0: *mut zend_array = (*__zv_0).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_0).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_0: *mut zend_array = zend_array_dup(_arr_0) as *mut zend_array;
                let mut __z_0: *mut zval = __zv_0;
                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_0).gc);
            }
            value = zend_hash_update(
                (*result).value.arr as *mut HashTable,
                zend_empty_string,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_FALSE => {
            let mut __zv_1: *mut zval = result;
            let mut _arr_1: *mut zend_array = (*__zv_1).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_1).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_1: *mut zend_array = zend_array_dup(_arr_1) as *mut zend_array;
                let mut __z_1: *mut zval = __zv_1;
                (*__z_1).value.arr = __arr_1 as *mut zend_array;
                (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_1).gc);
            }
            value = zend_hash_index_update(
                (*result).value.arr as *mut HashTable,
                0 as zend_ulong,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_TRUE => {
            let mut __zv_2: *mut zval = result;
            let mut _arr_2: *mut zend_array = (*__zv_2).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_2).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_2: *mut zend_array = zend_array_dup(_arr_2) as *mut zend_array;
                let mut __z_2: *mut zval = __zv_2;
                (*__z_2).value.arr = __arr_2 as *mut zend_array;
                (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_2).gc);
            }
            value = zend_hash_index_update(
                (*result).value.arr as *mut HashTable,
                1 as zend_ulong,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_LONG => {
            let mut __zv_3: *mut zval = result;
            let mut _arr_3: *mut zend_array = (*__zv_3).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_3).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_3: *mut zend_array = zend_array_dup(_arr_3) as *mut zend_array;
                let mut __z_3: *mut zval = __zv_3;
                (*__z_3).value.arr = __arr_3 as *mut zend_array;
                (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_3).gc);
            }
            value = zend_hash_index_update(
                (*result).value.arr as *mut HashTable,
                (*key).value.lval as zend_ulong,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_DOUBLE => {
            let mut lval: zend_long = zend_dval_to_lval_silent((*key).value.dval);
            if !zend_is_long_compatible((*key).value.dval, lval) {
                return FAILURE;
            }
            let mut __zv_4: *mut zval = result;
            let mut _arr_4: *mut zend_array = (*__zv_4).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_4).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_4: *mut zend_array = zend_array_dup(_arr_4) as *mut zend_array;
                let mut __z_4: *mut zval = __zv_4;
                (*__z_4).value.arr = __arr_4 as *mut zend_array;
                (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_4).gc);
            }
            value = zend_hash_index_update(
                (*result).value.arr as *mut HashTable,
                lval as zend_ulong,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_STRING => {
            let mut __zv_5: *mut zval = result;
            let mut _arr_5: *mut zend_array = (*__zv_5).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr_5).gc) > 1 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                let mut __arr_5: *mut zend_array = zend_array_dup(_arr_5) as *mut zend_array;
                let mut __z_5: *mut zval = __zv_5;
                (*__z_5).value.arr = __arr_5 as *mut zend_array;
                (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr_5).gc);
            }
            value = zend_symtable_update(
                (*result).value.arr as *mut HashTable,
                (*key).value.str_0 as *mut zend_string,
                value as *mut zval,
            ) as *mut zval;
        }
        _ => return FAILURE,
    }
    let mut _pz_0: *mut zval = value;
    if crate::zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz_0 as *mut zval);
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_add_array_unpack(
    mut result: *mut zval,
    mut array: *mut zval,
) -> zend_result {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(array) as ::core::ffi::c_int != IS_ARRAY {
        return FAILURE;
    }
    let mut __zv: *mut zval = result;
    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
        let mut __z: *mut zval = __zv;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr).gc);
    }
    let mut __ht: *const HashTable = (*array).value.arr;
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
    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    let mut current_block_41: u64;
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z_0;
        if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_0 = __z_0.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_0 as *mut Bucket;
            __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = __key;
            value = _z;
            if crate::zend_type_core::ptr_is_present(key.is_null()) {
                value = zend_hash_update(
                    (*result).value.arr as *mut HashTable,
                    key as *mut zend_string,
                    value as *mut zval,
                ) as *mut zval;
                current_block_41 = 1836292691772056875;
            } else if zval_get_type(result) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            {
                current_block_41 = 8831408221741692167;
            } else {
                value = zend_hash_next_index_insert(
                    (*result).value.arr as *mut HashTable,
                    value as *mut zval,
                ) as *mut zval;
                current_block_41 = 1836292691772056875;
            }
            match current_block_41 {
                8831408221741692167 => {}
                _ => {
                    if crate::zend_type_core::ptr_is_absent(value.is_null()) {
                        return FAILURE;
                    }
                    let mut _pz: *mut zval = value;
                    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_assign_dim(
    mut result: *mut zval,
    mut value: *mut zval,
    mut key: *const zval,
) -> zend_result {
    match zval_get_type(result) as ::core::ffi::c_int {
        IS_NULL | IS_FALSE => {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = result;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
        IS_ARRAY | 253 => {}
        IS_STRING => return FAILURE,
        _ => return FAILURE,
    }
    return ct_eval_add_array_elem(result, value, key);
}
#[inline]
unsafe extern "C" fn fetch_obj_prop(
    mut result: *mut *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    match zval_get_type(op2) as ::core::ffi::c_int {
        IS_STRING => {
            *result = zend_symtable_find((*op1).value.arr, (*op2).value.str_0 as *mut zend_string)
                as *mut zval;
            return SUCCESS;
        }
        _ => return FAILURE,
    };
}
#[inline]
unsafe extern "C" fn ct_eval_fetch_obj(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int {
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        if fetch_obj_prop(&raw mut value, op1, op2) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
            && crate::zend_type_core::ptr_is_present(value.is_null())
            && !(zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int)
        {
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            return SUCCESS;
        }
    }
    return FAILURE;
}
#[inline]
unsafe extern "C" fn ct_eval_isset_obj(
    mut result: *mut zval,
    mut extended_value: uint32_t,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int {
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        if fetch_obj_prop(&raw mut value, op1, op2) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
        if crate::zend_type_core::ptr_is_absent(value.is_null())
            || zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
        {
            return FAILURE;
        }
        return ct_eval_isset_isempty(result, extended_value, value);
    } else {
        (*result).u1.type_info = (if extended_value
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return SUCCESS;
    };
}
#[inline]
unsafe extern "C" fn ct_eval_del_obj_prop(
    mut result: *mut zval,
    mut key: *const zval,
) -> zend_result {
    match zval_get_type(key) as ::core::ffi::c_int {
        IS_STRING => {
            zend_symtable_del(
                (*result).value.arr as *mut HashTable,
                (*key).value.str_0 as *mut zend_string,
            );
        }
        _ => return FAILURE,
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_add_obj_prop(
    mut result: *mut zval,
    mut value: *mut zval,
    mut key: *const zval,
) -> zend_result {
    match zval_get_type(key) as ::core::ffi::c_int {
        IS_STRING => {
            value = zend_symtable_update(
                (*result).value.arr as *mut HashTable,
                (*key).value.str_0 as *mut zend_string,
                value as *mut zval,
            ) as *mut zval;
        }
        _ => return FAILURE,
    }
    let mut _pz: *mut zval = value;
    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_assign_obj(
    mut result: *mut zval,
    mut value: *mut zval,
    mut key: *const zval,
) -> zend_result {
    match zval_get_type(result) as ::core::ffi::c_int {
        IS_NULL | IS_FALSE => {
            empty_partial_object(result);
        }
        252 => {}
        _ => return FAILURE,
    }
    return ct_eval_add_obj_prop(result, value, key);
}
#[inline]
unsafe extern "C" fn ct_eval_incdec(
    mut result: *mut zval,
    mut opcode: uint8_t,
    mut op1: *mut zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int != IS_LONG
        && zval_get_type(op1) as ::core::ffi::c_int != IS_DOUBLE
        && zval_get_type(op1) as ::core::ffi::c_int != IS_NULL
    {
        return FAILURE;
    }
    let mut _z1: *mut zval = result;
    let mut _z2: *const zval = op1;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if opcode as ::core::ffi::c_int == ZEND_PRE_INC
        || opcode as ::core::ffi::c_int == ZEND_POST_INC
        || opcode as ::core::ffi::c_int == ZEND_PRE_INC_OBJ
        || opcode as ::core::ffi::c_int == ZEND_POST_INC_OBJ
    {
        increment_function(result as *mut zval);
    } else {
        if zval_get_type(op1) as ::core::ffi::c_int == IS_NULL {
            zval_ptr_dtor(result as *mut zval);
            return FAILURE;
        }
        decrement_function(result as *mut zval);
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_type_check(
    mut result: *mut zval,
    mut type_mask: uint32_t,
    mut op1: *mut zval,
) {
    let mut type_0: uint32_t = zval_get_type(op1) as uint32_t;
    if type_0 == PARTIAL_ARRAY as uint8_t as uint32_t {
        type_0 = IS_ARRAY as uint32_t;
    } else if type_0 == PARTIAL_OBJECT as uint8_t as uint32_t {
        type_0 = IS_OBJECT as uint32_t;
    }
    (*result).u1.type_info = (if type_mask >> type_0 & 1 as uint32_t != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[inline]
unsafe extern "C" fn ct_eval_in_array(
    mut result: *mut zval,
    mut extended_value: uint32_t,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut res: bool = false;
    if zval_get_type(op2) as ::core::ffi::c_int != IS_ARRAY {
        return FAILURE;
    }
    ht = (*op2).value.arr as *mut HashTable;
    if (zval_get_type(op1) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        res = zend_hash_exists(ht, (*op1).value.str_0 as *mut zend_string);
    } else if crate::zend_type_core::value_is_nonzero(extended_value) {
        if (zval_get_type(op1) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            res = zend_hash_index_exists(ht, (*op1).value.lval as zend_ulong);
        } else {
            res = 0 as ::core::ffi::c_int != 0;
        }
    } else if zval_get_type(op1) as ::core::ffi::c_int <= IS_FALSE {
        res = zend_hash_exists(ht, zend_empty_string);
    } else {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut key_tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        res = 0 as ::core::ffi::c_int != 0;
        let mut __ht: *const HashTable = ht;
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
                key = (*_p).key as *mut zend_string;
                let mut __z: *mut zval = &raw mut key_tmp;
                let mut __s: *mut zend_string = key;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info =
                    (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                if zend_compare(op1 as *mut zval, &raw mut key_tmp) == 0 as ::core::ffi::c_int {
                    res = 1 as ::core::ffi::c_int != 0;
                    break;
                }
            }
            _p = _p.offset(1);
        }
    }
    (*result).u1.type_info = (if crate::zend_type_core::value_is_nonzero(res as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn ct_eval_array_key_exists(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(op2) as ::core::ffi::c_int != IS_ARRAY
        && !(zval_get_type(op2) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    if zval_get_type(op1) as ::core::ffi::c_int != IS_STRING
        && zval_get_type(op1) as ::core::ffi::c_int != IS_LONG
        && zval_get_type(op1) as ::core::ffi::c_int != IS_NULL
    {
        return FAILURE;
    }
    if fetch_array_elem(&raw mut value, op2, op1) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if zval_get_type(op2) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        && (crate::zend_type_core::ptr_is_absent(value.is_null())
            || zval_get_type(value) as ::core::ffi::c_int == BOT as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    (*result).u1.type_info = (if crate::zend_type_core::ptr_is_present(value.is_null()) { IS_TRUE } else { IS_FALSE }) as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn can_ct_eval_func_call(
    mut func: *mut zend_function,
    mut name: *mut zend_string,
    mut num_args: uint32_t,
    mut args: *mut *mut zval,
) -> bool {
    // Round 73: `serialize` carries @compile-time-eval in its stub
    // (ext/standard/basic_functions.stub.php), but it violates the
    // flag's contract (Zend/Optimizer/sccp.c, can_ct_eval_func_call:
    // "must always produce the same result for the same arguments,
    // and have no dependence on global state"): double formatting
    // reads PG(serialize_precision), which ini_set() can change at
    // runtime. C never observes the fold on CLI code — the optimizer
    // only runs via opcache (ZendAccelerator.c), and -r/eval code is
    // never optimized — but the harness runs the optimizer on every
    // top-level unit (round 10), so `serialize(1/3)` was folded at
    // compile time with the startup precision (-1) and a later
    // ini_set('serialize_precision', 3) had no effect (oracle:
    // d:0.333;). Exclude it here; the other 176 flagged functions
    // were audited and are pure or process-constant.
    if zend_string_equals_cstr(
        name,
        b"serialize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        return false_0 != 0;
    }
    if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_COMPILE_TIME_EVAL as uint32_t) {
        return true_0 != 0;
    }
    if zend_string_equals_cstr(
        name,
        b"dirname\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return true_0 != 0;
    }
    if num_args == 2 as uint32_t {
        if zend_string_equals_cstr(
            name,
            b"str_repeat\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut overflow: bool = false;
            return zval_get_type(*args.offset(0 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_int
                == IS_STRING
                && zval_get_type(*args.offset(1 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_int
                    == IS_LONG
                && zend_safe_address(
                    (*(**args.offset(0 as ::core::ffi::c_int as isize))
                        .value
                        .str_0)
                        .len,
                    (**args.offset(1 as ::core::ffi::c_int as isize)).value.lval as size_t,
                    0 as size_t,
                    &raw mut overflow,
                ) < (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t
                && !overflow;
        }
        return false_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn ct_eval_func_call_ex(
    mut op_array: *mut zend_op_array,
    mut result: *mut zval,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut args: *mut *mut zval,
) -> zend_result {
    let mut i: uint32_t = 0;
    let mut name: *mut zend_string = (*func).common.function_name;
    if crate::zend_type_core::value_is_one(num_args)
        && zval_get_type(*args.offset(0 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
            == IS_STRING
        && zend_optimizer_eval_special_func_call(
            result,
            name,
            (**args.offset(0 as ::core::ffi::c_int as isize))
                .value
                .str_0 as *mut zend_string,
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if !can_ct_eval_func_call(func, name, num_args, args) {
        return FAILURE;
    }
    let mut prev_execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    let mut execute_data: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut dummy_frame: zend_execute_data = _zend_execute_data {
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
    let mut dummy_opline: zend_op = _zend_op {
        handler: ::core::ptr::null::<::core::ffi::c_void>(),
        op1: _znode_op { constant: 0 },
        op2: _znode_op { constant: 0 },
        result: _znode_op { constant: 0 },
        extended_value: 0,
        lineno: 0,
        opcode: 0,
        op1_type: 0,
        op2_type: 0,
        result_type: 0,
    };
    memset(
        &raw mut dummy_frame as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_execute_data>() as size_t,
    );
    memset(
        &raw mut dummy_opline as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_op>() as size_t,
    );
    dummy_frame.func = op_array as *mut zend_function;
    dummy_frame.opline = &raw mut dummy_opline;
    dummy_opline.opcode = ZEND_DO_FCALL as uint8_t;
    execute_data = _safe_emalloc(
        num_args as size_t,
        ::core::mem::size_of::<zval>() as size_t,
        ((::core::mem::size_of::<zend_execute_data>() as usize)
            .wrapping_add(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(1 as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int
            as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
    ) as *mut zend_execute_data;
    memset(
        execute_data as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_execute_data>() as size_t,
    );
    (*execute_data).prev_execute_data = &raw mut dummy_frame;
    executor_globals.current_execute_data = execute_data as *mut _zend_execute_data;
    executor_globals.capture_warnings_during_sccp = 1 as ::core::ffi::c_int;
    (*execute_data).func = func;
    (*execute_data).This.u2.num_args = num_args;
    i = 0 as uint32_t;
    while i < num_args {
        let mut _z1: *mut zval = (execute_data as *mut zval).offset(
            ((::core::mem::size_of::<zend_execute_data>() as usize)
                .wrapping_add(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                as ::core::ffi::c_int
                + i as ::core::ffi::c_int) as isize,
        );
        let mut _z2: *const zval = *args.offset(i as isize);
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        i = i.wrapping_add(1);
    }
    (*result).u1.type_info = IS_NULL as uint32_t;
    (*func)
        .internal_function
        .handler
        .expect("non-null function pointer")(execute_data, result);
    i = 0 as uint32_t;
    while i < num_args {
        zval_ptr_dtor_nogc(
            (execute_data as *mut zval)
                .offset((ZEND_CALL_FRAME_SLOT + i as ::core::ffi::c_int) as isize),
        );
        i = i.wrapping_add(1);
    }
    let mut retval: zend_result = SUCCESS;
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zval_ptr_dtor(result as *mut zval);
        zend_clear_exception();
        retval = FAILURE;
    } else if executor_globals.capture_warnings_during_sccp > 1 as ::core::ffi::c_int {
        zval_ptr_dtor(result as *mut zval);
        retval = FAILURE;
    }
    executor_globals.capture_warnings_during_sccp = 0 as ::core::ffi::c_int;
    _efree(execute_data as *mut ::core::ffi::c_void);
    executor_globals.current_execute_data = prev_execute_data as *mut _zend_execute_data;
    return retval;
}
#[inline]
unsafe extern "C" fn ct_eval_func_call(
    mut op_array: *mut zend_op_array,
    mut result: *mut zval,
    mut name: *mut zend_string,
    mut num_args: uint32_t,
    mut args: *mut *mut zval,
) -> zend_result {
    let mut func: *mut zend_function =
        zend_hash_find_ptr(compiler_globals.function_table, name as *mut zend_string)
            as *mut zend_function;
    if crate::zend_type_core::ptr_is_absent(func.is_null()) || (*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        return FAILURE;
    }
    return ct_eval_func_call_ex(op_array, result, func, num_args, args);
}
unsafe extern "C" fn sccp_visit_instr(
    mut scdf: *mut scdf_ctx,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) {
    let mut ctx: *mut sccp_ctx = scdf as *mut sccp_ctx;
    let mut op1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut op2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    op1 = get_op1_value(ctx, opline, ssa_op);
    op2 = get_op2_value(ctx, opline, ssa_op);
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSIGN => {
            if zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
                && (*(*(*ctx).scdf.ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0 & MAY_BE_REF as uint32_t != 0
            {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, op2);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, op2);
                }
            }
            return;
        }
        ZEND_ASSIGN_DIM => {
            let mut data: *mut zval = get_op1_value(
                ctx,
                opline.offset(1 as ::core::ffi::c_int as isize),
                ssa_op.offset(1 as ::core::ffi::c_int as isize),
            );
            if (*(*(*ctx).scdf.ssa).var_info.offset((*ssa_op).op1_use as isize)).type_0 & MAY_BE_ANY as uint32_t == 0 as uint32_t
            {
                op1 = &raw mut executor_globals.uninitialized_zval;
            }
            if zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(data) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if crate::zend_type_core::ptr_is_present(op2.is_null()) {
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
            }
            if crate::zend_type_core::ptr_is_present(op2.is_null())
                && zval_get_type(op2) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    empty_partial_array(&raw mut zv);
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                return;
            }
            if zval_get_type(data) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                if (zval_get_type(op1) as ::core::ffi::c_int
                    == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    || zval_get_type(op1) as ::core::ffi::c_int == IS_NULL
                    || zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE
                    || zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY)
                    && (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                {
                    if zval_get_type(op1) as ::core::ffi::c_int == IS_NULL
                        || zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE
                    {
                        empty_partial_array(&raw mut zv);
                    } else {
                        dup_partial_array(&raw mut zv, op1);
                    }
                    if crate::zend_type_core::ptr_is_absent(op2.is_null()) {
                        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                        }
                    } else if ct_eval_del_array_elem(&raw mut zv, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                        }
                    } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
            } else {
                if zval_get_type(op1) as ::core::ffi::c_int
                    == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                {
                    dup_partial_array(&raw mut zv, op1);
                } else {
                    let mut _z1: *mut zval = &raw mut zv;
                    let mut _z2: *const zval = op1;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                }
                if crate::zend_type_core::ptr_is_absent(op2.is_null())
                    && zval_get_type(&raw mut zv) as ::core::ffi::c_int
                        == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, data);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                    }
                } else if ct_eval_assign_dim(&raw mut zv, data, op2) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    if zval_get_type(data) as ::core::ffi::c_int
                        == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                        || zval_get_type(data) as ::core::ffi::c_int
                            == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                    {
                        zv.u1.type_info = (PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                            | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, data);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                    }
                } else {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            }
            return;
        }
        ZEND_ASSIGN_OBJ => {
            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                && (*(*(*ctx).scdf.ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                    as ::core::ffi::c_int
                    == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
            {
                let mut data_0: *mut zval = get_op1_value(
                    ctx,
                    opline.offset(1 as ::core::ffi::c_int as isize),
                    ssa_op.offset(1 as ::core::ffi::c_int as isize),
                );
                let mut var_info: *mut zend_ssa_var_info = (*(*ctx).scdf.ssa)
                    .var_info
                    .offset((*ssa_op).op1_use as isize)
                    as *mut zend_ssa_var_info;
                if crate::zend_type_core::ptr_is_absent((*var_info).ce.is_null())
                    || crate::zend_type_core::flags_any_set((*(*var_info).ce).ce_flags, ZEND_ACC_HAS_TYPE_HINTS as uint32_t)
                    || crate::zend_type_core::flags_are_clear((*(*var_info).ce).ce_flags, ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES as uint32_t)
                {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                    return;
                }
                if zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                    return;
                }
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(data_0) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    empty_partial_object(&raw mut zv);
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                    return;
                }
                if zval_get_type(data_0) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if zval_get_type(op1) as ::core::ffi::c_int
                        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                        || zval_get_type(op1) as ::core::ffi::c_int == IS_NULL
                        || zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE
                    {
                        if zval_get_type(op1) as ::core::ffi::c_int == IS_NULL
                            || zval_get_type(op1) as ::core::ffi::c_int == IS_FALSE
                        {
                            empty_partial_object(&raw mut zv);
                        } else {
                            dup_partial_object(&raw mut zv, op1);
                        }
                        if ct_eval_del_obj_prop(&raw mut zv, op2) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int
                        {
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                            }
                        } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                        }
                        zval_ptr_dtor_nogc(&raw mut zv);
                    } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                } else {
                    if zval_get_type(op1) as ::core::ffi::c_int
                        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                    {
                        dup_partial_object(&raw mut zv, op1);
                    } else {
                        let mut _z1_0: *mut zval = &raw mut zv;
                        let mut _z2_0: *const zval = op1;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_0).gc);
                        }
                    }
                    if ct_eval_assign_obj(&raw mut zv, data_0, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, data_0);
                        }
                        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                        }
                    } else {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                        }
                        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                        }
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                }
            } else {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
            }
            return;
        }
        ZEND_SEND_VAL | ZEND_SEND_VAR => {
            let mut call: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
            if crate::zend_type_core::ptr_is_absent((*ctx).call_map.is_null()) {
                return;
            }
            call =
                *(*ctx)
                    .call_map
                    .offset(opline.offset_from((*(*ctx).scdf.op_array).opcodes)
                        as ::core::ffi::c_long as isize);
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int
                || crate::zend_type_core::ptr_is_absent(call.is_null())
                || crate::zend_type_core::ptr_is_absent((*call).caller_call_opline.is_null())
                || (*(*call).caller_call_opline).opcode as ::core::ffi::c_int != ZEND_DO_ICALL
            {
                return;
            }
            opline = (*call).caller_call_opline;
            ssa_op =
                (*(*ctx).scdf.ssa)
                    .ops
                    .offset(opline.offset_from((*(*ctx).scdf.op_array).opcodes)
                        as ::core::ffi::c_long as isize) as *mut zend_ssa_op;
        }
        ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT => {
            let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ADD_ARRAY_ELEMENT {
                result = (*ctx).values.offset((*ssa_op).result_use as isize) as *mut zval;
                if zval_get_type(result) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                    return;
                }
                if zval_get_type(result) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
            }
            if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
            }
            if crate::zend_type_core::ptr_is_present(op2.is_null()) {
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == IS_NULL {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    return;
                }
            }
            if crate::zend_type_core::ptr_is_present(result.is_null()) && zval_get_type(result) as ::core::ffi::c_int == IS_NULL {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                return;
            }
            if crate::zend_type_core::ptr_is_present(op2.is_null())
                && zval_get_type(op2) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
            {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    empty_partial_array(&raw mut zv);
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                return;
            }
            if crate::zend_type_core::ptr_is_present(op1.is_null())
                && zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
                || crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t)
            {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    if crate::zend_type_core::ptr_is_absent(result.is_null()) {
                        empty_partial_array(&raw mut zv);
                    } else {
                        (*result).u1.type_info = (PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                            | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT)
                            as uint32_t;
                        let mut _z1_1: *mut zval = &raw mut zv;
                        let mut _z2_1: *const zval = result;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        (*result).u1.type_info = IS_NULL as uint32_t;
                    }
                    if crate::zend_type_core::ptr_is_absent(op2.is_null()) {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                        }
                    } else if ct_eval_del_array_elem(&raw mut zv, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                        }
                    } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else {
                if crate::zend_type_core::ptr_is_present(result.is_null()) {
                    let mut _z1_2: *mut zval = &raw mut zv;
                    let mut _z2_2: *const zval = result;
                    let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                    let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                    (*_z1_2).value.counted = _gc_2;
                    (*_z1_2).u1.type_info = _t_2;
                    (*result).u1.type_info = IS_NULL as uint32_t;
                } else {
                    let mut __arr: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z: *mut zval = &raw mut zv;
                    (*__z).value.arr = __arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                }
                if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                    if crate::zend_type_core::ptr_is_absent(op2.is_null())
                        && zval_get_type(&raw mut zv) as ::core::ffi::c_int
                            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                        }
                    } else if ct_eval_add_array_elem(&raw mut zv, op1, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if zval_get_type(op1) as ::core::ffi::c_int
                            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                            || zval_get_type(op1) as ::core::ffi::c_int
                                == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                        {
                            zv.u1.type_info = (PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                                | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT)
                                as uint32_t;
                        }
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                        }
                    } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            }
            return;
        }
        ZEND_ADD_ARRAY_UNPACK => {
            let mut result_0: *mut zval =
                (*ctx).values.offset((*ssa_op).result_use as isize) as *mut zval;
            if zval_get_type(result_0) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
                || zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                return;
            }
            if zval_get_type(result_0) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(result_0) as ::core::ffi::c_int == IS_NULL {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
                return;
            }
            let mut _z1_3: *mut zval = &raw mut zv;
            let mut _z2_3: *const zval = result_0;
            let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
            let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
            (*_z1_3).value.counted = _gc_3;
            (*_z1_3).u1.type_info = _t_3;
            (*result_0).u1.type_info = IS_NULL as uint32_t;
            if ct_eval_add_array_unpack(&raw mut zv, op1) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
            zval_ptr_dtor_nogc(&raw mut zv);
            return;
        }
        ZEND_NEW => {
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int
                && (*(*(*ctx).scdf.ssa)
                    .vars
                    .offset((*ssa_op).result_def as isize))
                .escape_state() as ::core::ffi::c_int
                    == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
            {
                empty_partial_object(&raw mut zv);
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
            return;
        }
        ZEND_ASSIGN_STATIC_PROP_REF | ZEND_ASSIGN_OBJ_REF => {
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
            }
            if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op2_def, &raw mut (*ctx).bot);
            }
            opline = opline.offset(1);
            ssa_op = ssa_op.offset(1);
            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
            }
        }
        _ => {}
    }
    if crate::zend_type_core::ptr_is_present(op1.is_null()) && zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
        || crate::zend_type_core::ptr_is_present(op2.is_null()) && zval_get_type(op2) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
    {
        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
        }
        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
            set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
        }
        if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int {
            set_value(scdf, ctx, (*ssa_op).op2_def, &raw mut (*ctx).bot);
        }
        return;
    }
    let mut current_block_1219: u64;
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ADD
        | ZEND_SUB
        | ZEND_MUL
        | ZEND_DIV
        | ZEND_MOD
        | ZEND_POW
        | ZEND_SL
        | ZEND_SR
        | ZEND_CONCAT
        | ZEND_FAST_CONCAT
        | ZEND_IS_EQUAL
        | ZEND_IS_NOT_EQUAL
        | ZEND_IS_SMALLER
        | ZEND_IS_SMALLER_OR_EQUAL
        | ZEND_IS_IDENTICAL
        | ZEND_IS_NOT_IDENTICAL
        | ZEND_BW_OR
        | ZEND_BW_AND
        | ZEND_BW_XOR
        | ZEND_BOOL_XOR
        | ZEND_CASE
        | ZEND_CASE_STRICT => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_binary_op(&raw mut zv, (*opline).opcode, op1, op2) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_ASSIGN_OP | ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP | ZEND_ASSIGN_STATIC_PROP_OP => {
            if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
            }
            if crate::zend_type_core::ptr_is_present(op2.is_null()) {
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
            }
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP {
                if ct_eval_binary_op(&raw mut zv, (*opline).extended_value as uint8_t, op1, op2)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                    }
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                    current_block_1219 = 6068668576025767538;
                } else {
                    current_block_1219 = 12780156703094162358;
                }
            } else if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_DIM_OP {
                if (zval_get_type(op1) as ::core::ffi::c_int
                    == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    || zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY)
                    && (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                    && crate::zend_type_core::ptr_is_present(op2.is_null())
                {
                    let mut tmp: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut data_1: *mut zval = get_op1_value(
                        ctx,
                        opline.offset(1 as ::core::ffi::c_int as isize),
                        ssa_op.offset(1 as ::core::ffi::c_int as isize),
                    );
                    if zval_get_type(data_1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                        return;
                    }
                    if ct_eval_fetch_dim(&raw mut tmp, op1, op2, 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if zval_get_type(data_1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
                        {
                            dup_partial_array(&raw mut zv, op1);
                            ct_eval_del_array_elem(&raw mut zv, op2);
                            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                            }
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                            }
                            zval_ptr_dtor_nogc(&raw mut tmp);
                            zval_ptr_dtor_nogc(&raw mut zv);
                            current_block_1219 = 6068668576025767538;
                        } else if ct_eval_binary_op(
                            &raw mut tmp,
                            (*opline).extended_value as uint8_t,
                            &raw mut tmp,
                            data_1,
                        ) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                        {
                            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                            }
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                            }
                            zval_ptr_dtor_nogc(&raw mut tmp);
                            current_block_1219 = 6068668576025767538;
                        } else {
                            if zval_get_type(op1) as ::core::ffi::c_int
                                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                            {
                                dup_partial_array(&raw mut zv, op1);
                            } else {
                                let mut _z1_4: *mut zval = &raw mut zv;
                                let mut _z2_4: *const zval = op1;
                                let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                                let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                                (*_z1_4).value.counted = _gc_4;
                                (*_z1_4).u1.type_info = _t_4;
                                if crate::zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_4).gc);
                                }
                            }
                            if ct_eval_assign_dim(&raw mut zv, &raw mut tmp, op2)
                                as ::core::ffi::c_int
                                == SUCCESS as ::core::ffi::c_int
                            {
                                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut tmp);
                                }
                                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                                }
                                zval_ptr_dtor_nogc(&raw mut tmp);
                                zval_ptr_dtor_nogc(&raw mut zv);
                                current_block_1219 = 6068668576025767538;
                            } else {
                                zval_ptr_dtor_nogc(&raw mut tmp);
                                zval_ptr_dtor_nogc(&raw mut zv);
                                current_block_1219 = 12780156703094162358;
                            }
                        }
                    } else {
                        current_block_1219 = 12780156703094162358;
                    }
                } else {
                    current_block_1219 = 12780156703094162358;
                }
            } else if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ_OP {
                if crate::zend_type_core::ptr_is_present(op1.is_null())
                    && zval_get_type(op1) as ::core::ffi::c_int
                        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                    && (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                    && (*(*(*ctx).scdf.ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                        as ::core::ffi::c_int
                        == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                {
                    let mut tmp_0: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut data_2: *mut zval = get_op1_value(
                        ctx,
                        opline.offset(1 as ::core::ffi::c_int as isize),
                        ssa_op.offset(1 as ::core::ffi::c_int as isize),
                    );
                    if zval_get_type(data_2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                        return;
                    }
                    if ct_eval_fetch_obj(&raw mut tmp_0, op1, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if zval_get_type(data_2) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
                        {
                            dup_partial_object(&raw mut zv, op1);
                            ct_eval_del_obj_prop(&raw mut zv, op2);
                            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                            }
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                            }
                            zval_ptr_dtor_nogc(&raw mut tmp_0);
                            zval_ptr_dtor_nogc(&raw mut zv);
                            current_block_1219 = 6068668576025767538;
                        } else if ct_eval_binary_op(
                            &raw mut tmp_0,
                            (*opline).extended_value as uint8_t,
                            &raw mut tmp_0,
                            data_2,
                        ) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                        {
                            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                            }
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                            }
                            zval_ptr_dtor_nogc(&raw mut tmp_0);
                            current_block_1219 = 6068668576025767538;
                        } else {
                            dup_partial_object(&raw mut zv, op1);
                            if ct_eval_assign_obj(&raw mut zv, &raw mut tmp_0, op2)
                                as ::core::ffi::c_int
                                == SUCCESS as ::core::ffi::c_int
                            {
                                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut tmp_0);
                                }
                                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                                }
                                zval_ptr_dtor_nogc(&raw mut tmp_0);
                                zval_ptr_dtor_nogc(&raw mut zv);
                                current_block_1219 = 6068668576025767538;
                            } else {
                                zval_ptr_dtor_nogc(&raw mut tmp_0);
                                zval_ptr_dtor_nogc(&raw mut zv);
                                current_block_1219 = 12780156703094162358;
                            }
                        }
                    } else {
                        current_block_1219 = 12780156703094162358;
                    }
                } else {
                    current_block_1219 = 12780156703094162358;
                }
            } else {
                current_block_1219 = 12780156703094162358;
            }
            match current_block_1219 {
                6068668576025767538 => {}
                _ => {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                }
            }
        }
        ZEND_PRE_INC_OBJ | ZEND_PRE_DEC_OBJ | ZEND_POST_INC_OBJ | ZEND_POST_DEC_OBJ => {
            if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op1) as ::core::ffi::c_int
                    == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
                    && (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                    && (*(*(*ctx).scdf.ssa).vars.offset((*ssa_op).op1_def as isize)).escape_state()
                        as ::core::ffi::c_int
                        == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                {
                    let mut tmp1: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut tmp2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    if ct_eval_fetch_obj(&raw mut tmp1, op1, op2) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        if ct_eval_incdec(&raw mut tmp2, (*opline).opcode, &raw mut tmp1)
                            as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int
                        {
                            dup_partial_object(&raw mut zv, op1);
                            ct_eval_assign_obj(&raw mut zv, &raw mut tmp2, op2);
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_INC_OBJ
                                || (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_DEC_OBJ
                            {
                                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut tmp2);
                                }
                            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut tmp1);
                            }
                            zval_ptr_dtor_nogc(&raw mut tmp1);
                            zval_ptr_dtor_nogc(&raw mut tmp2);
                            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                            }
                            zval_ptr_dtor_nogc(&raw mut zv);
                            current_block_1219 = 6068668576025767538;
                        } else {
                            zval_ptr_dtor_nogc(&raw mut tmp1);
                            current_block_1219 = 4758148040648029111;
                        }
                    } else {
                        current_block_1219 = 4758148040648029111;
                    }
                } else {
                    current_block_1219 = 4758148040648029111;
                }
            } else {
                current_block_1219 = 4758148040648029111;
            }
            match current_block_1219 {
                6068668576025767538 => {}
                _ => {
                    if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                    }
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                }
            }
        }
        ZEND_PRE_INC | ZEND_PRE_DEC => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_incdec(&raw mut zv, (*opline).opcode, op1) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
                }
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            }
        }
        ZEND_POST_INC | ZEND_POST_DEC => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, op1);
            }
            if ct_eval_incdec(&raw mut zv, (*opline).opcode, op1) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_BW_NOT | ZEND_BOOL_NOT => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else if zend_optimizer_eval_unary_op(&raw mut zv, (*opline).opcode, op1)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_CAST => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else if zend_optimizer_eval_cast(&raw mut zv, (*opline).extended_value, op1)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_BOOL | ZEND_JMPZ_EX | ZEND_JMPNZ_EX => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_bool_cast(&raw mut zv, op1) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_STRLEN => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zend_optimizer_eval_strlen(&raw mut zv, op1) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_YIELD_FROM => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY
                && zend_hash_num_elements((*op1).value.arr) == 0 as uint32_t
            {
                zv.u1.type_info = IS_NULL as uint32_t;
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_COUNT => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op1) as ::core::ffi::c_int == IS_ARRAY {
                let mut __z_0: *mut zval = &raw mut zv;
                (*__z_0).value.lval = zend_hash_num_elements((*op1).value.arr) as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_IN_ARRAY => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_in_array(&raw mut zv, (*opline).extended_value, op1, op2)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_ARRAY_KEY_EXISTS => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_array_key_exists(&raw mut zv, op1, op2) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_FETCH_DIM_R | ZEND_FETCH_DIM_IS | ZEND_FETCH_LIST_R => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_fetch_dim(
                &raw mut zv,
                op1,
                op2,
                ((*opline).opcode as ::core::ffi::c_int != ZEND_FETCH_LIST_R) as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_ISSET_ISEMPTY_DIM_OBJ => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_isset_dim(&raw mut zv, (*opline).extended_value, op1, op2)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_FETCH_OBJ_R | ZEND_FETCH_OBJ_IS => {
            if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if ct_eval_fetch_obj(&raw mut zv, op1, op2) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                    current_block_1219 = 6068668576025767538;
                } else {
                    current_block_1219 = 2516735554875399560;
                }
            } else {
                current_block_1219 = 2516735554875399560;
            }
            match current_block_1219 {
                6068668576025767538 => {}
                _ => {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                }
            }
        }
        ZEND_ISSET_ISEMPTY_PROP_OBJ => {
            if crate::zend_type_core::ptr_is_present(op1.is_null()) {
                if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                    return;
                }
                if ct_eval_isset_obj(&raw mut zv, (*opline).extended_value, op1, op2)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                    current_block_1219 = 6068668576025767538;
                } else {
                    current_block_1219 = 179275600979802058;
                }
            } else {
                current_block_1219 = 179275600979802058;
            }
            match current_block_1219 {
                6068668576025767538 => {}
                _ => {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                    }
                }
            }
        }
        ZEND_QM_ASSIGN | ZEND_JMP_SET | ZEND_COALESCE | ZEND_COPY_TMP => {
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, op1);
            }
        }
        ZEND_JMP_NULL => {
            match (*opline).extended_value & ZEND_SHORT_CIRCUITING_CHAIN_MASK as uint32_t {
                0 => {
                    zv.u1.type_info = IS_NULL as uint32_t;
                }
                1 => {
                    zv.u1.type_info = IS_FALSE as uint32_t;
                }
                2 => {
                    zv.u1.type_info = IS_TRUE as uint32_t;
                }
                _ => {
                    unreachable!();
                }
            }
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
            }
        }
        ZEND_FETCH_CLASS => {
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, op2);
            }
        }
        ZEND_ISSET_ISEMPTY_CV => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_isset_isempty(&raw mut zv, (*opline).extended_value, op1)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_TYPE_CHECK => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            ct_eval_type_check(&raw mut zv, (*opline).extended_value, op1);
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
            }
            zval_ptr_dtor_nogc(&raw mut zv);
        }
        ZEND_INSTANCEOF => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            zv.u1.type_info = IS_FALSE as uint32_t;
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
            }
        }
        ZEND_ROPE_INIT => {
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else if zend_optimizer_eval_cast(&raw mut zv, IS_STRING as uint32_t, op2)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_ROPE_ADD | ZEND_ROPE_END => {
            if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if zval_get_type(op2) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
                return;
            }
            if ct_eval_binary_op(&raw mut zv, ZEND_CONCAT as uint8_t, op1, op2)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                }
                zval_ptr_dtor_nogc(&raw mut zv);
            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
        }
        ZEND_DO_ICALL => {
            let mut call_0: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
            let mut name: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut args: [*mut zval; 3] = [
                ::core::ptr::null_mut::<zval>(),
                ::core::ptr::null_mut::<zval>(),
                ::core::ptr::null_mut::<zval>(),
            ];
            let mut i: ::core::ffi::c_int = 0;
            if crate::zend_type_core::ptr_is_absent((*ctx).call_map.is_null()) {
                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            } else {
                call_0 = *(*ctx)
                    .call_map
                    .offset(opline.offset_from((*(*ctx).scdf.op_array).opcodes)
                        as ::core::ffi::c_long as isize);
                name = (*(*ctx).scdf.op_array)
                    .literals
                    .offset((*(*call_0).caller_init_opline).op2.constant as isize);
                if !((*ssa_op).result_def < 0 as ::core::ffi::c_int
                    || zval_get_type(
                        (*ctx).values.offset((*ssa_op).result_def as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == BOT as ::core::ffi::c_int)
                {
                    if (*call_0).num_args > 3 as ::core::ffi::c_int
                        || crate::zend_type_core::value_is_nonzero((*call_0).send_unpack as ::core::ffi::c_int)
                        || crate::zend_type_core::value_is_nonzero((*call_0).is_prototype as ::core::ffi::c_int)
                        || crate::zend_type_core::value_is_nonzero((*call_0).named_args as ::core::ffi::c_int)
                    {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                        }
                    } else {
                        i = 0 as ::core::ffi::c_int;
                        while i < (*call_0).num_args {
                            let mut opline_0: *mut zend_op = (*(&raw mut (*call_0).arg_info
                                as *mut zend_send_arg_info)
                                .offset(i as isize))
                            .opline;
                            if (*opline_0).opcode as ::core::ffi::c_int != ZEND_SEND_VAL
                                && (*opline_0).opcode as ::core::ffi::c_int != ZEND_SEND_VAR
                            {
                                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                                }
                                return;
                            }
                            args[i as usize] = get_op1_value(
                                ctx,
                                opline_0,
                                (*(*ctx).scdf.ssa).ops.offset(
                                    opline_0.offset_from((*(*ctx).scdf.op_array).opcodes)
                                        as ::core::ffi::c_long
                                        as isize,
                                ) as *mut zend_ssa_op,
                            );
                            if !args[i as usize].is_null() {
                                if zval_get_type(args[i as usize]) as ::core::ffi::c_int
                                    == BOT as ::core::ffi::c_int
                                    || zval_get_type(args[i as usize]) as ::core::ffi::c_int
                                        == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                                {
                                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                        set_value(
                                            scdf,
                                            ctx,
                                            (*ssa_op).result_def,
                                            &raw mut (*ctx).bot,
                                        );
                                    }
                                    return;
                                } else if zval_get_type(args[i as usize]) as ::core::ffi::c_int
                                    == TOP as ::core::ffi::c_int
                                {
                                    return;
                                }
                            }
                            i += 1;
                        }
                        if zval_get_type(
                            (*ctx).values.offset((*ssa_op).result_def as isize) as *mut zval
                        ) as ::core::ffi::c_int
                            == TOP as ::core::ffi::c_int
                        {
                            if ct_eval_func_call(
                                (*scdf).op_array,
                                &raw mut zv,
                                (*name).value.str_0 as *mut zend_string,
                                (*call_0).num_args as uint32_t,
                                &raw mut args as *mut *mut zval,
                            ) as ::core::ffi::c_int
                                == SUCCESS as ::core::ffi::c_int
                            {
                                if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                                }
                                zval_ptr_dtor_nogc(&raw mut zv);
                            } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                            }
                        }
                    }
                }
            }
        }
        ZEND_FRAMELESS_ICALL_0
        | ZEND_FRAMELESS_ICALL_1
        | ZEND_FRAMELESS_ICALL_2
        | ZEND_FRAMELESS_ICALL_3 => {
            if !((*ssa_op).result_def < 0 as ::core::ffi::c_int
                || zval_get_type((*ctx).values.offset((*ssa_op).result_def as isize) as *mut zval)
                    as ::core::ffi::c_int
                    == BOT as ::core::ffi::c_int)
            {
                let mut args_0: [*mut zval; 3] = [
                    ::core::ptr::null_mut::<zval>(),
                    ::core::ptr::null_mut::<zval>(),
                    ::core::ptr::null_mut::<zval>(),
                ];
                let mut func: *mut zend_function =
                    *zend_flf_functions.offset((*opline).extended_value as isize);
                let mut num_args: uint32_t =
                    ((*opline).opcode as ::core::ffi::c_int - ZEND_FRAMELESS_ICALL_0) as uint32_t;
                let mut current_block_1171: u64;
                match num_args {
                    3 => {
                        let mut op_data: *mut zend_op =
                            opline.offset(1 as ::core::ffi::c_int as isize);
                        args_0[2 as ::core::ffi::c_int as usize] = get_op1_value(
                            ctx,
                            op_data,
                            (*(*ctx).scdf.ssa)
                                .ops
                                .offset(op_data.offset_from((*(*ctx).scdf.op_array).opcodes)
                                    as ::core::ffi::c_long
                                    as isize) as *mut zend_ssa_op,
                        );
                        current_block_1171 = 3987581054846130006;
                    }
                    2 => {
                        current_block_1171 = 3987581054846130006;
                    }
                    1 => {
                        current_block_1171 = 14714348068788147674;
                    }
                    _ => {
                        current_block_1171 = 9956836028376099100;
                    }
                }
                match current_block_1171 {
                    3987581054846130006 => {
                        args_0[1 as ::core::ffi::c_int as usize] = get_op2_value(
                            ctx,
                            opline,
                            (*(*ctx).scdf.ssa)
                                .ops
                                .offset(opline.offset_from((*(*ctx).scdf.op_array).opcodes)
                                    as ::core::ffi::c_long
                                    as isize) as *mut zend_ssa_op,
                        );
                        current_block_1171 = 14714348068788147674;
                    }
                    _ => {}
                }
                match current_block_1171 {
                    14714348068788147674 => {
                        args_0[0 as ::core::ffi::c_int as usize] = get_op1_value(
                            ctx,
                            opline,
                            (*(*ctx).scdf.ssa)
                                .ops
                                .offset(opline.offset_from((*(*ctx).scdf.op_array).opcodes)
                                    as ::core::ffi::c_long
                                    as isize) as *mut zend_ssa_op,
                        );
                    }
                    _ => {}
                }
                let mut i_0: uint32_t = 0 as uint32_t;
                while i_0 < num_args {
                    if args_0[i_0 as usize].is_null() {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                        }
                        return;
                    } else if zval_get_type(args_0[i_0 as usize]) as ::core::ffi::c_int
                        == BOT as ::core::ffi::c_int
                        || zval_get_type(args_0[i_0 as usize]) as ::core::ffi::c_int
                            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    {
                        if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                            set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                        }
                        return;
                    } else if zval_get_type(args_0[i_0 as usize]) as ::core::ffi::c_int
                        == TOP as ::core::ffi::c_int
                    {
                        return;
                    }
                    i_0 = i_0.wrapping_add(1);
                }
                if ct_eval_func_call_ex(
                    (*scdf).op_array,
                    &raw mut zv,
                    func,
                    num_args,
                    &raw mut args_0 as *mut *mut zval,
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                        set_value(scdf, ctx, (*ssa_op).result_def, &raw mut zv);
                    }
                    zval_ptr_dtor_nogc(&raw mut zv);
                } else if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                    set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
                }
            }
        }
        _ => {
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).result_def, &raw mut (*ctx).bot);
            }
            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op1_def, &raw mut (*ctx).bot);
            }
            if (*ssa_op).op2_def >= 0 as ::core::ffi::c_int {
                set_value(scdf, ctx, (*ssa_op).op2_def, &raw mut (*ctx).bot);
            }
        }
    };
}
unsafe extern "C" fn value_from_type_and_range(
    mut ctx: *mut sccp_ctx,
    mut var_num: ::core::ffi::c_int,
    mut tmp: *mut zval,
) -> *mut zval {
    let mut ssa: *mut zend_ssa = (*ctx).scdf.ssa;
    let mut info: *mut zend_ssa_var_info =
        (*ssa).var_info.offset(var_num as isize) as *mut zend_ssa_var_info;
    if crate::zend_type_core::flags_any_set((*info).type_0, MAY_BE_UNDEF as uint32_t) {
        return ::core::ptr::null_mut::<zval>();
    }
    if crate::zend_type_core::flags_are_clear((*info).type_0, MAY_BE_ANY as uint32_t) {
        return ::core::ptr::null_mut::<zval>();
    }
    if (*info).type_0 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_NULL) as uint32_t == 0 {
        if (*(*ssa).vars.offset(var_num as isize)).definition >= 0 as ::core::ffi::c_int
            && (*(*(*ctx).scdf.op_array)
                .opcodes
                .offset((*(*ssa).vars.offset(var_num as isize)).definition as isize))
            .opcode as ::core::ffi::c_int
                == ZEND_VERIFY_RETURN_TYPE
        {
            return ::core::ptr::null_mut::<zval>();
        }
        (*tmp).u1.type_info = IS_NULL as uint32_t;
        return tmp;
    }
    if (*info).type_0 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_FALSE) as uint32_t == 0 {
        if (*(*ssa).vars.offset(var_num as isize)).definition >= 0 as ::core::ffi::c_int
            && (*(*(*ctx).scdf.op_array)
                .opcodes
                .offset((*(*ssa).vars.offset(var_num as isize)).definition as isize))
            .opcode as ::core::ffi::c_int
                == ZEND_VERIFY_RETURN_TYPE
        {
            return ::core::ptr::null_mut::<zval>();
        }
        (*tmp).u1.type_info = IS_FALSE as uint32_t;
        return tmp;
    }
    if (*info).type_0 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_TRUE) as uint32_t == 0 {
        if (*(*ssa).vars.offset(var_num as isize)).definition >= 0 as ::core::ffi::c_int
            && (*(*(*ctx).scdf.op_array)
                .opcodes
                .offset((*(*ssa).vars.offset(var_num as isize)).definition as isize))
            .opcode as ::core::ffi::c_int
                == ZEND_VERIFY_RETURN_TYPE
        {
            return ::core::ptr::null_mut::<zval>();
        }
        (*tmp).u1.type_info = IS_TRUE as uint32_t;
        return tmp;
    }
    if (*info).type_0 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) as uint32_t == 0
        && crate::zend_type_core::value_is_nonzero((*info).has_range() as ::core::ffi::c_int)
        && !(*info).range.overflow
        && !(*info).range.underflow
        && (*info).range.min == (*info).range.max
    {
        let mut __z: *mut zval = tmp;
        (*__z).value.lval = (*info).range.min;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return tmp;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn sccp_mark_feasible_successors(
    mut scdf: *mut scdf_ctx,
    mut block_num: ::core::ffi::c_int,
    mut block: *mut zend_basic_block,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) {
    let mut ctx: *mut sccp_ctx = scdf as *mut sccp_ctx;
    let mut op1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut s: ::core::ffi::c_int = 0;
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSERT_CHECK
        | ZEND_CATCH
        | ZEND_FE_FETCH_R
        | ZEND_FE_FETCH_RW
        | ZEND_BIND_INIT_STATIC_OR_JMP => {
            scdf_mark_edge_feasible(
                scdf,
                block_num,
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
            );
            scdf_mark_edge_feasible(
                scdf,
                block_num,
                *(*block).successors.offset(1 as ::core::ffi::c_int as isize),
            );
            return;
        }
        _ => {}
    }
    op1 = get_op1_value(ctx, opline, ssa_op);
    if zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
        op1 = value_from_type_and_range(ctx, (*ssa_op).op1_use, &raw mut zv);
    }
    if crate::zend_type_core::ptr_is_absent(op1.is_null()) || zval_get_type(op1) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
        s = 0 as ::core::ffi::c_int;
        while s < (*block).successors_count {
            scdf_mark_edge_feasible(scdf, block_num, *(*block).successors.offset(s as isize));
            s += 1;
        }
        return;
    }
    if zval_get_type(op1) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
        return;
    }
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_JMPZ | ZEND_JMPZ_EX => {
            if ct_eval_bool_cast(&raw mut zv, op1) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
                );
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize),
                );
                return;
            }
            s = (zval_get_type(&raw mut zv) as ::core::ffi::c_int == IS_TRUE) as ::core::ffi::c_int;
        }
        ZEND_JMPNZ | ZEND_JMPNZ_EX | ZEND_JMP_SET => {
            if ct_eval_bool_cast(&raw mut zv, op1) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
                );
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize),
                );
                return;
            }
            s = (zval_get_type(&raw mut zv) as ::core::ffi::c_int == IS_FALSE)
                as ::core::ffi::c_int;
        }
        ZEND_COALESCE => {
            s = (zval_get_type(op1) as ::core::ffi::c_int == IS_NULL) as ::core::ffi::c_int;
        }
        ZEND_JMP_NULL => {
            s = (zval_get_type(op1) as ::core::ffi::c_int != IS_NULL) as ::core::ffi::c_int;
        }
        ZEND_FE_RESET_R | ZEND_FE_RESET_RW => {
            if zval_get_type(op1) as ::core::ffi::c_int != IS_ARRAY
                || zval_get_type(op1) as ::core::ffi::c_int
                    == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    && zend_hash_num_elements((*op1).value.arr) == 0 as uint32_t
            {
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
                );
                scdf_mark_edge_feasible(
                    scdf,
                    block_num,
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize),
                );
                return;
            }
            s = (zend_hash_num_elements((*op1).value.arr) != 0 as uint32_t) as ::core::ffi::c_int;
        }
        ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
            let mut strict_comparison: bool = (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH;
            let mut type_0: uint8_t = zval_get_type(op1);
            let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
                && type_0 as ::core::ffi::c_int == IS_LONG
                || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                    && type_0 as ::core::ffi::c_int == IS_STRING
                || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                    && (type_0 as ::core::ffi::c_int == IS_LONG
                        || type_0 as ::core::ffi::c_int == IS_STRING);
            if correct_type {
                let mut op_array: *mut zend_op_array = (*scdf).op_array;
                let mut ssa: *mut zend_ssa = (*scdf).ssa;
                let mut jmptable: *mut HashTable =
                    (*(*op_array).literals.offset((*opline).op2.constant as isize))
                        .value
                        .arr as *mut HashTable;
                let mut jmp_zv: *mut zval = if type_0 as ::core::ffi::c_int == IS_LONG {
                    zend_hash_index_find(jmptable, (*op1).value.lval as zend_ulong) as *mut zval
                } else {
                    zend_hash_find(jmptable, (*op1).value.str_0 as *mut zend_string) as *mut zval
                };
                let mut target: ::core::ffi::c_int = 0;
                if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                    target = *(*ssa).cfg.map.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*jmp_zv).value.lval as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as ::core::ffi::c_int;
                } else {
                    target = *(*ssa).cfg.map.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as ::core::ffi::c_int;
                }
                scdf_mark_edge_feasible(scdf, block_num, target);
                return;
            } else if strict_comparison {
                let mut op_array_0: *mut zend_op_array = (*scdf).op_array;
                let mut ssa_0: *mut zend_ssa = (*scdf).ssa;
                let mut target_0: ::core::ffi::c_int = *(*ssa_0).cfg.map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array_0).opcodes)
                        as ::core::ffi::c_long as isize,
                ) as ::core::ffi::c_int;
                scdf_mark_edge_feasible(scdf, block_num, target_0);
                return;
            }
            s = (*block).successors_count - 1 as ::core::ffi::c_int;
        }
        _ => {
            s = 0 as ::core::ffi::c_int;
            while s < (*block).successors_count {
                scdf_mark_edge_feasible(scdf, block_num, *(*block).successors.offset(s as isize));
                s += 1;
            }
            return;
        }
    }
    scdf_mark_edge_feasible(scdf, block_num, *(*block).successors.offset(s as isize));
}
unsafe extern "C" fn sccp_values_differ(
    mut p1: *const ::core::ffi::c_void,
    mut p2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: *const zval = p1 as *const zval;
    let mut b: *const zval = p2 as *const zval;
    if zval_get_type(a) as ::core::ffi::c_int != zval_get_type(b) as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    if zval_get_type(a) as ::core::ffi::c_int == IS_DOUBLE {
        return (memcmp(
            &raw const (*a).value.dval as *const ::core::ffi::c_void,
            &raw const (*b).value.dval as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if zval_get_type(a) as ::core::ffi::c_int == IS_ARRAY {
        return ((*a).value.arr != (*b).value.arr
            && zend_hash_compare(
                (*a).value.arr as *mut HashTable,
                (*b).value.arr as *mut HashTable,
                Some(
                    sccp_values_differ
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                1 as ::core::ffi::c_int != 0,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    return !zend_is_identical(a as *const zval, b as *const zval) as ::core::ffi::c_int;
}
unsafe extern "C" fn join_hash_tables(
    mut ret: *mut HashTable,
    mut ht1: *mut HashTable,
    mut ht2: *mut HashTable,
) {
    let mut index: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut val2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = ht1;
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
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            index = __h;
            key = __key;
            val1 = _z;
            if crate::zend_type_core::ptr_is_present(key.is_null()) {
                val2 = zend_hash_find(ht2, key as *mut zend_string) as *mut zval;
            } else {
                val2 = zend_hash_index_find(ht2, index) as *mut zval;
            }
            if crate::zend_type_core::ptr_is_present(val2.is_null())
                && sccp_values_differ(
                    val1 as *const ::core::ffi::c_void,
                    val2 as *const ::core::ffi::c_void,
                ) == 0
            {
                if crate::zend_type_core::ptr_is_present(key.is_null()) {
                    val1 = zend_hash_add_new(ret, key as *mut zend_string, val1 as *mut zval)
                        as *mut zval;
                } else {
                    val1 = zend_hash_index_add_new(ret, index, val1 as *mut zval) as *mut zval;
                }
                let mut _pz: *mut zval = val1;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
}
unsafe extern "C" fn join_partial_arrays(mut a: *mut zval, mut b: *mut zval) -> zend_result {
    let mut ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(a) as ::core::ffi::c_int != IS_ARRAY
        && !(zval_get_type(a) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int)
        || zval_get_type(b) as ::core::ffi::c_int != IS_ARRAY
            && !(zval_get_type(b) as ::core::ffi::c_int
                == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    empty_partial_array(&raw mut ret);
    join_hash_tables(
        ret.value.arr as *mut HashTable,
        (*a).value.arr as *mut HashTable,
        (*b).value.arr as *mut HashTable,
    );
    zval_ptr_dtor_nogc(a as *mut zval);
    let mut _z1: *mut zval = a;
    let mut _z2: *const zval = &raw mut ret;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return SUCCESS;
}
unsafe extern "C" fn join_partial_objects(mut a: *mut zval, mut b: *mut zval) -> zend_result {
    let mut ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !(zval_get_type(a) as ::core::ffi::c_int == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int)
        || !(zval_get_type(b) as ::core::ffi::c_int
            == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int)
    {
        return FAILURE;
    }
    empty_partial_object(&raw mut ret);
    join_hash_tables(
        ret.value.arr as *mut HashTable,
        (*a).value.arr as *mut HashTable,
        (*b).value.arr as *mut HashTable,
    );
    zval_ptr_dtor_nogc(a as *mut zval);
    let mut _z1: *mut zval = a;
    let mut _z2: *const zval = &raw mut ret;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return SUCCESS;
}
unsafe extern "C" fn join_phi_values(mut a: *mut zval, mut b: *mut zval, mut escape: bool) {
    if zval_get_type(a) as ::core::ffi::c_int == BOT as ::core::ffi::c_int
        || zval_get_type(b) as ::core::ffi::c_int == TOP as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(a) as ::core::ffi::c_int == TOP as ::core::ffi::c_int {
        zval_ptr_dtor_nogc(a as *mut zval);
        let mut _z1: *mut zval = a;
        let mut _z2: *const zval = b;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return;
    }
    if zval_get_type(b) as ::core::ffi::c_int == BOT as ::core::ffi::c_int {
        zval_ptr_dtor_nogc(a as *mut zval);
        (*a).u1.type_info = BOT as uint32_t;
        return;
    }
    if zval_get_type(a) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
        || zval_get_type(b) as ::core::ffi::c_int == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
    {
        if join_partial_arrays(a, b) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            zval_ptr_dtor_nogc(a as *mut zval);
            (*a).u1.type_info = BOT as uint32_t;
        }
    } else if zval_get_type(a) as ::core::ffi::c_int
        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
        || zval_get_type(b) as ::core::ffi::c_int == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
    {
        if crate::zend_type_core::value_is_nonzero(escape as ::core::ffi::c_int)
            || join_partial_objects(a, b) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(a as *mut zval);
            (*a).u1.type_info = BOT as uint32_t;
        }
    } else if sccp_values_differ(
        a as *const ::core::ffi::c_void,
        b as *const ::core::ffi::c_void,
    ) != 0
    {
        if join_partial_arrays(a, b) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            zval_ptr_dtor_nogc(a as *mut zval);
            (*a).u1.type_info = BOT as uint32_t;
        }
    }
}
unsafe extern "C" fn sccp_visit_phi(mut scdf: *mut scdf_ctx, mut phi: *mut zend_ssa_phi) {
    let mut ctx: *mut sccp_ctx = scdf as *mut sccp_ctx;
    let mut ssa: *mut zend_ssa = (*scdf).ssa;
    if !(zval_get_type((*ctx).values.offset((*phi).ssa_var as isize) as *mut zval)
        as ::core::ffi::c_int
        == BOT as ::core::ffi::c_int)
    {
        let mut block: *mut zend_basic_block =
            (*ssa).cfg.blocks.offset((*phi).block as isize) as *mut zend_basic_block;
        let mut predecessors: *mut ::core::ffi::c_int = (*ssa)
            .cfg
            .predecessors
            .offset((*block).predecessor_offset as isize)
            as *mut ::core::ffi::c_int;
        let mut i: ::core::ffi::c_int = 0;
        let mut result: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        result.u1.type_info = TOP as uint32_t;
        if (*phi).pi >= 0 as ::core::ffi::c_int {
            if scdf_is_edge_feasible(scdf, (*phi).pi, (*phi).block) {
                join_phi_values(
                    &raw mut result,
                    (*ctx)
                        .values
                        .offset(*(*phi).sources.offset(0 as ::core::ffi::c_int as isize) as isize)
                        as *mut zval,
                    (*(*ssa).vars.offset((*phi).ssa_var as isize)).escape_state()
                        as ::core::ffi::c_int
                        != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int,
                );
            }
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < (*block).predecessors_count {
                if scdf_is_edge_feasible(scdf, *predecessors.offset(i as isize), (*phi).block) {
                    join_phi_values(
                        &raw mut result,
                        (*ctx)
                            .values
                            .offset(*(*phi).sources.offset(i as isize) as isize)
                            as *mut zval,
                        (*(*ssa).vars.offset((*phi).ssa_var as isize)).escape_state()
                            as ::core::ffi::c_int
                            != ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int,
                    );
                }
                i += 1;
            }
        }
        set_value(scdf, ctx, (*phi).ssa_var, &raw mut result);
        zval_ptr_dtor_nogc(&raw mut result);
    }
}
unsafe extern "C" fn remove_call(
    mut ctx: *mut sccp_ctx,
    mut opline: *mut zend_op,
    mut ssa_op: *mut zend_ssa_op,
) -> ::core::ffi::c_int {
    let mut ssa: *mut zend_ssa = (*ctx).scdf.ssa;
    let mut op_array: *mut zend_op_array = (*ctx).scdf.op_array;
    let mut call: *mut zend_call_info = ::core::ptr::null_mut::<zend_call_info>();
    let mut i: ::core::ffi::c_int = 0;
    call = *(*ctx)
        .call_map
        .offset(opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize);
    zend_ssa_remove_instr(ssa, opline, ssa_op);
    zend_ssa_remove_instr(
        ssa,
        (*call).caller_init_opline,
        (*ssa)
            .ops
            .offset((*call).caller_init_opline.offset_from((*op_array).opcodes)
                as ::core::ffi::c_long as isize) as *mut zend_ssa_op,
    );
    i = 0 as ::core::ffi::c_int;
    while i < (*call).num_args {
        zend_ssa_remove_instr(
            ssa,
            (*(&raw mut (*call).arg_info as *mut zend_send_arg_info).offset(i as isize)).opline,
            (*ssa).ops.offset(
                (*(&raw mut (*call).arg_info as *mut zend_send_arg_info).offset(i as isize))
                    .opline
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as isize,
            ) as *mut zend_ssa_op,
        );
        i += 1;
    }
    (*call).callee_func = ::core::ptr::null_mut::<zend_function>();
    return (*call).num_args + 2 as ::core::ffi::c_int;
}
unsafe extern "C" fn try_remove_definition(
    mut ctx: *mut sccp_ctx,
    mut var_num: ::core::ffi::c_int,
    mut var: *mut zend_ssa_var,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut ssa: *mut zend_ssa = (*ctx).scdf.ssa;
    let mut op_array: *mut zend_op_array = (*ctx).scdf.op_array;
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*var).definition >= 0 as ::core::ffi::c_int {
        let mut opline: *mut zend_op =
            (*op_array).opcodes.offset((*var).definition as isize) as *mut zend_op;
        let mut ssa_op: *mut zend_ssa_op =
            (*ssa).ops.offset((*var).definition as isize) as *mut zend_ssa_op;
        if (*ssa_op).result_def == var_num {
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN {
                if (*var).use_chain < 0 as ::core::ffi::c_int && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null()) {
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    zend_ssa_remove_result_def(ssa, ssa_op);
                }
                return 0 as ::core::ffi::c_int;
            }
            if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                || (*ssa_op).op2_def >= 0 as ::core::ffi::c_int
            {
                if (*var).use_chain < 0 as ::core::ffi::c_int && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null()) {
                    match (*opline).opcode as ::core::ffi::c_int {
                        ZEND_ASSIGN
                        | ZEND_ASSIGN_REF
                        | ZEND_ASSIGN_DIM
                        | ZEND_ASSIGN_OBJ
                        | ZEND_ASSIGN_OBJ_REF
                        | ZEND_ASSIGN_STATIC_PROP
                        | ZEND_ASSIGN_STATIC_PROP_REF
                        | ZEND_ASSIGN_OP
                        | ZEND_ASSIGN_DIM_OP
                        | ZEND_ASSIGN_OBJ_OP
                        | ZEND_ASSIGN_STATIC_PROP_OP
                        | ZEND_PRE_INC
                        | ZEND_PRE_DEC
                        | ZEND_PRE_INC_OBJ
                        | ZEND_PRE_DEC_OBJ
                        | ZEND_DO_ICALL
                        | ZEND_DO_UCALL
                        | ZEND_DO_FCALL_BY_NAME
                        | ZEND_DO_FCALL
                        | ZEND_INCLUDE_OR_EVAL
                        | ZEND_YIELD
                        | ZEND_YIELD_FROM
                        | ZEND_ASSERT_CHECK => {
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            zend_ssa_remove_result_def(ssa, ssa_op);
                        }
                        _ => {}
                    }
                }
                return 0 as ::core::ffi::c_int;
            } else if (*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ_EX
                || (*opline).opcode as ::core::ffi::c_int == ZEND_JMPNZ_EX
                || (*opline).opcode as ::core::ffi::c_int == ZEND_JMP_SET
                || (*opline).opcode as ::core::ffi::c_int == ZEND_COALESCE
                || (*opline).opcode as ::core::ffi::c_int == ZEND_JMP_NULL
                || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_RESET_R
                || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_RESET_RW
                || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_R
                || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_RW
                || (*opline).opcode as ::core::ffi::c_int == ZEND_NEW
            {
                return 0 as ::core::ffi::c_int;
            } else if (*var).use_chain >= 0 as ::core::ffi::c_int || crate::zend_type_core::ptr_is_present((*var).phi_use_chain.is_null())
            {
                if crate::zend_type_core::ptr_is_present(value.is_null())
                    && (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_QM_ASSIGN
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_FETCH_CLASS
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_ROPE_INIT
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_ROPE_ADD
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_INIT_ARRAY
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_ELEMENT
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_UNPACK
                {
                    let mut old_type: uint8_t = (*opline).result_type;
                    let mut old_var: uint32_t = (*opline).result.var;
                    (*ssa_op).result_def = -(1 as ::core::ffi::c_int);
                    if (*opline).opcode as ::core::ffi::c_int == ZEND_DO_ICALL {
                        removed_ops = remove_call(ctx, opline, ssa_op) - 1 as ::core::ffi::c_int;
                    } else {
                        let mut has_op_data: bool =
                            (*opline).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_3;
                        zend_ssa_remove_instr(ssa, opline, ssa_op);
                        removed_ops += 1;
                        if has_op_data {
                            zend_ssa_remove_instr(
                                ssa,
                                opline.offset(1 as ::core::ffi::c_int as isize),
                                ssa_op.offset(1 as ::core::ffi::c_int as isize),
                            );
                            removed_ops += 1;
                        }
                    }
                    (*ssa_op).result_def = var_num;
                    (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                    (*opline).result_type = old_type;
                    (*opline).result.var = old_var;
                    let mut _pz: *mut zval = value;
                    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
                    zend_optimizer_update_op1_const((*ctx).scdf.op_array, opline, value);
                }
                return 0 as ::core::ffi::c_int;
            } else if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
                && (!value_known((*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval)
                    || zval_get_type((*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    || zval_get_type((*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int)
            {
                return 0 as ::core::ffi::c_int;
            } else if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0
                && (!value_known((*ctx).values.offset((*ssa_op).op1_use as isize) as *mut zval)
                    || zval_get_type((*ctx).values.offset((*ssa_op).op1_use as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
                    || zval_get_type((*ctx).values.offset((*ssa_op).op1_use as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int)
            {
                if (*opline).opcode as ::core::ffi::c_int == ZEND_TYPE_CHECK
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL
                {
                    zend_ssa_remove_result_def(ssa, ssa_op);
                    (*opline).opcode = ZEND_FREE as uint8_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    removed_ops += 1;
                } else {
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                zend_ssa_remove_result_def(ssa, ssa_op);
                if (*opline).opcode as ::core::ffi::c_int == ZEND_DO_ICALL {
                    removed_ops = remove_call(ctx, opline, ssa_op);
                } else {
                    let mut has_op_data_0: bool =
                        (*opline).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_3;
                    zend_ssa_remove_instr(ssa, opline, ssa_op);
                    removed_ops += 1;
                    if has_op_data_0 {
                        zend_ssa_remove_instr(
                            ssa,
                            opline.offset(1 as ::core::ffi::c_int as isize),
                            ssa_op.offset(1 as ::core::ffi::c_int as isize),
                        );
                        removed_ops += 1;
                    }
                }
            }
        } else if (*ssa_op).op1_def == var_num {
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN {
                return 0 as ::core::ffi::c_int;
            }
            if crate::zend_type_core::ptr_is_absent(value.is_null()) {
                let mut current_block_84: u64;
                match (*opline).opcode as ::core::ffi::c_int {
                    ZEND_ASSIGN_DIM
                    | ZEND_ASSIGN_OBJ
                    | ZEND_ASSIGN_OP
                    | ZEND_ASSIGN_DIM_OP
                    | ZEND_ASSIGN_OBJ_OP
                    | ZEND_ASSIGN_STATIC_PROP_OP => {
                        if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int
                            && !value_known(
                                (*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval
                            )
                            || (*ssa_op.offset(1 as ::core::ffi::c_int as isize)).op1_use
                                >= 0 as ::core::ffi::c_int
                                && !value_known((*ctx).values.offset(
                                    (*ssa_op.offset(1 as ::core::ffi::c_int as isize)).op1_use
                                        as isize,
                                ) as *mut zval)
                        {
                            return 0 as ::core::ffi::c_int;
                        }
                        current_block_84 = 10213293998891106930;
                    }
                    ZEND_PRE_INC_OBJ | ZEND_PRE_DEC_OBJ | ZEND_POST_INC_OBJ | ZEND_POST_DEC_OBJ => {
                        if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int
                            && !value_known(
                                (*ctx).values.offset((*ssa_op).op2_use as isize) as *mut zval
                            )
                        {
                            return 0 as ::core::ffi::c_int;
                        }
                        current_block_84 = 10213293998891106930;
                    }
                    ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT => {
                        if (*opline).op2_type as ::core::ffi::c_int == IS_UNUSED {
                            return 0 as ::core::ffi::c_int;
                        }
                        current_block_84 = 13742274996326904267;
                    }
                    _ => {
                        current_block_84 = 13742274996326904267;
                    }
                }
                match current_block_84 {
                    13742274996326904267 => {
                        if zend_may_throw(opline, ssa_op, op_array, ssa) {
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    _ => {}
                }
            }
            if (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                    < 0 as ::core::ffi::c_int
                    && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                        .phi_use_chain
                        .is_null()
                {
                    zend_ssa_remove_result_def(ssa, ssa_op);
                    (*opline).result_type = IS_UNUSED as uint8_t;
                } else if (*opline).opcode as ::core::ffi::c_int != ZEND_PRE_INC
                    && (*opline).opcode as ::core::ffi::c_int != ZEND_PRE_DEC
                {
                    return removed_ops;
                }
            }
            if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                zval_ptr_dtor_nogc(
                    (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                );
                (*(*op_array).literals.offset((*opline).op2.constant as isize))
                    .u1
                    .type_info = IS_NULL as uint32_t;
            } else if (*ssa_op).op2_use >= 0 as ::core::ffi::c_int {
                if (*ssa_op).op2_use != (*ssa_op).op1_use {
                    zend_ssa_unlink_use_chain(ssa, (*var).definition, (*ssa_op).op2_use);
                }
                (*ssa_op).op2_use = -(1 as ::core::ffi::c_int);
                (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
            }
            match (*opline).opcode as ::core::ffi::c_int {
                ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ => {
                    removed_ops += 1;
                    zend_ssa_remove_instr(
                        ssa,
                        opline.offset(1 as ::core::ffi::c_int as isize),
                        ssa_op.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
                ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP | ZEND_ASSIGN_STATIC_PROP_OP => {
                    removed_ops += 1;
                    zend_ssa_remove_instr(
                        ssa,
                        opline.offset(1 as ::core::ffi::c_int as isize),
                        ssa_op.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
                _ => {}
            }
            if crate::zend_type_core::ptr_is_present(value.is_null()) {
                (*opline).opcode = ZEND_ASSIGN as uint8_t;
                (*opline).op2_type = IS_CONST as uint8_t;
                (*opline).op2.constant = zend_optimizer_add_literal(op_array, value) as uint32_t;
                let mut _pz_0: *mut zval = value;
                if crate::zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz_0 as *mut zval);
                }
            } else {
                removed_ops += 1;
                if (*var).use_chain >= 0 as ::core::ffi::c_int || crate::zend_type_core::ptr_is_present((*var).phi_use_chain.is_null()) {
                    zend_ssa_rename_var_uses(
                        ssa,
                        (*ssa_op).op1_def,
                        (*ssa_op).op1_use,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
                zend_ssa_remove_op1_def(ssa, ssa_op);
                zend_ssa_remove_instr(ssa, opline, ssa_op);
            }
        }
    } else if crate::zend_type_core::ptr_is_present((*var).definition_phi.is_null())
        && (*var).use_chain < 0 as ::core::ffi::c_int
        && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
    {
        zend_ssa_remove_phi(ssa, (*var).definition_phi);
    }
    return removed_ops;
}
unsafe extern "C" fn replace_constant_operands(mut ctx: *mut sccp_ctx) -> ::core::ffi::c_int {
    let mut ssa: *mut zend_ssa = (*ctx).scdf.ssa;
    let mut op_array: *mut zend_op_array = (*ctx).scdf.op_array;
    let mut i: ::core::ffi::c_int = 0;
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current_block_41: u64;
    i = (*ssa).vars_count - 1 as ::core::ffi::c_int;
    while i >= (*op_array).last_var {
        let mut var: *mut zend_ssa_var = (*ssa).vars.offset(i as isize) as *mut zend_ssa_var;
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut use_0: ::core::ffi::c_int = 0;
        if zval_get_type((*ctx).values.offset(i as isize) as *mut zval) as ::core::ffi::c_int
            == PARTIAL_ARRAY as uint8_t as ::core::ffi::c_int
            || zval_get_type((*ctx).values.offset(i as isize) as *mut zval) as ::core::ffi::c_int
                == PARTIAL_OBJECT as uint8_t as ::core::ffi::c_int
        {
            if zval_delref_p((*ctx).values.offset(i as isize) as *mut zval) == 0 {
                zend_array_destroy((*(*ctx).values.offset(i as isize)).value.arr as *mut HashTable);
            }
            (*(*ctx).values.offset(i as isize)).u1.type_info = BOT as uint32_t;
            if (*var).use_chain < 0 as ::core::ffi::c_int && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                || crate::zend_type_core::value_is_nonzero((*var).no_val() as ::core::ffi::c_int)
            {
                removed_ops += try_remove_definition(ctx, i, var, ::core::ptr::null_mut::<zval>());
            }
        } else {
            if value_known((*ctx).values.offset(i as isize) as *mut zval) {
                value = (*ctx).values.offset(i as isize) as *mut zval;
                current_block_41 = 5143058163439228106;
            } else {
                value = value_from_type_and_range(ctx, i, &raw mut tmp);
                if crate::zend_type_core::ptr_is_absent(value.is_null()) {
                    current_block_41 = 14916268686031723178;
                } else {
                    current_block_41 = 5143058163439228106;
                }
            }
            match current_block_41 {
                14916268686031723178 => {}
                _ => {
                    let mut _var_num: ::core::ffi::c_int =
                        var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
                    let mut next: ::core::ffi::c_int = 0;
                    use_0 = (*var).use_chain;
                    while use_0 >= 0 as ::core::ffi::c_int {
                        next = zend_ssa_next_use((*ssa).ops, _var_num, use_0);
                        let mut opline: *mut zend_op =
                            (*op_array).opcodes.offset(use_0 as isize) as *mut zend_op;
                        let mut ssa_op: *mut zend_ssa_op =
                            (*ssa).ops.offset(use_0 as isize) as *mut zend_ssa_op;
                        if try_replace_op1(ctx, opline, ssa_op, i, value) {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_NOP {
                                removed_ops += 1;
                            }
                            if (*ssa_op).op1_use != (*ssa_op).op2_use {
                                zend_ssa_unlink_use_chain(ssa, use_0, (*ssa_op).op1_use);
                            } else {
                                (*ssa_op).op2_use_chain = (*ssa_op).op1_use_chain;
                            }
                            (*ssa_op).op1_use = -(1 as ::core::ffi::c_int);
                            (*ssa_op).op1_use_chain = -(1 as ::core::ffi::c_int);
                        }
                        if try_replace_op2(ctx, opline, ssa_op, i, value) {
                            if (*ssa_op).op2_use != (*ssa_op).op1_use {
                                zend_ssa_unlink_use_chain(ssa, use_0, (*ssa_op).op2_use);
                            }
                            (*ssa_op).op2_use = -(1 as ::core::ffi::c_int);
                            (*ssa_op).op2_use_chain = -(1 as ::core::ffi::c_int);
                        }
                        use_0 = next;
                    }
                    if value_known((*ctx).values.offset(i as isize) as *mut zval) {
                        removed_ops += try_remove_definition(ctx, i, var, value);
                    }
                }
            }
        }
        i -= 1;
    }
    return removed_ops;
}
unsafe extern "C" fn sccp_context_init(
    mut ctx: *mut zend_optimizer_ctx,
    mut sccp: *mut sccp_ctx,
    mut ssa: *mut zend_ssa,
    mut op_array: *mut zend_op_array,
    mut call_map: *mut *mut zend_call_info,
) {
    let mut i: ::core::ffi::c_int = 0;
    (*sccp).call_map = call_map;
    (*sccp).values = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (::core::mem::size_of::<zval>() as size_t).wrapping_mul((*ssa).vars_count as size_t),
    ) as *mut zval;
    (*sccp).top.u1.type_info = TOP as uint32_t;
    (*sccp).bot.u1.type_info = BOT as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < (*op_array).last_var {
        (*(*sccp).values.offset(i as isize)).u1.type_info = BOT as uint32_t;
        i += 1;
    }
    while i < (*ssa).vars_count {
        if (*(*ssa).vars.offset(i as isize)).alias() != 0 {
            (*(*sccp).values.offset(i as isize)).u1.type_info = BOT as uint32_t;
        } else {
            (*(*sccp).values.offset(i as isize)).u1.type_info = TOP as uint32_t;
        }
        i += 1;
    }
}
unsafe extern "C" fn sccp_context_free(mut sccp: *mut sccp_ctx) {
    let mut i: ::core::ffi::c_int = 0;
    i = (*(*sccp).scdf.op_array).last_var;
    while i < (*(*sccp).scdf.ssa).vars_count {
        zval_ptr_dtor_nogc((*sccp).values.offset(i as isize) as *mut zval);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn sccp_optimize_op_array(
    mut ctx: *mut zend_optimizer_ctx,
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut call_map: *mut *mut zend_call_info,
) -> ::core::ffi::c_int {
    let mut sccp: sccp_ctx = _sccp_ctx {
        scdf: _scdf_ctx {
            op_array: ::core::ptr::null_mut::<zend_op_array>(),
            ssa: ::core::ptr::null_mut::<zend_ssa>(),
            instr_worklist: ::core::ptr::null_mut::<zend_ulong>(),
            phi_var_worklist: ::core::ptr::null_mut::<zend_ulong>(),
            block_worklist: ::core::ptr::null_mut::<zend_ulong>(),
            executable_blocks: ::core::ptr::null_mut::<zend_ulong>(),
            feasible_edges: ::core::ptr::null_mut::<zend_ulong>(),
            instr_worklist_len: 0,
            phi_var_worklist_len: 0,
            block_worklist_len: 0,
            handlers: C2RustUnnamed_15 {
                visit_instr: None,
                visit_phi: None,
                mark_feasible_successors: None,
            },
        },
        call_map: ::core::ptr::null_mut::<*mut zend_call_info>(),
        values: ::core::ptr::null_mut::<zval>(),
        top: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        bot: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut checkpoint: *mut ::core::ffi::c_void = zend_arena_checkpoint((*ctx).arena);
    sccp_context_init(ctx, &raw mut sccp, ssa, op_array, call_map);
    sccp.scdf.handlers.visit_instr = Some(
        sccp_visit_instr
            as unsafe extern "C" fn(*mut scdf_ctx, *mut zend_op, *mut zend_ssa_op) -> (),
    )
        as Option<unsafe extern "C" fn(*mut _scdf_ctx, *mut zend_op, *mut zend_ssa_op) -> ()>;
    sccp.scdf.handlers.visit_phi =
        Some(sccp_visit_phi as unsafe extern "C" fn(*mut scdf_ctx, *mut zend_ssa_phi) -> ())
            as Option<unsafe extern "C" fn(*mut _scdf_ctx, *mut zend_ssa_phi) -> ()>;
    sccp.scdf.handlers.mark_feasible_successors = Some(
        sccp_mark_feasible_successors
            as unsafe extern "C" fn(
                *mut scdf_ctx,
                ::core::ffi::c_int,
                *mut zend_basic_block,
                *mut zend_op,
                *mut zend_ssa_op,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                *mut _scdf_ctx,
                ::core::ffi::c_int,
                *mut zend_basic_block,
                *mut zend_op,
                *mut zend_ssa_op,
            ) -> (),
        >;
    scdf_init(ctx, &raw mut sccp.scdf, op_array, ssa);
    scdf_solve(
        &raw mut sccp.scdf,
        b"SCCP\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_SCCP as zend_long) {
        let mut i: ::core::ffi::c_int = 0;
        let mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        i = (*op_array).last_var;
        while i < (*ssa).vars_count {
            let mut zv: *mut zval = sccp.values.offset(i as isize) as *mut zval;
            if !(zval_get_type(zv) as ::core::ffi::c_int == TOP as ::core::ffi::c_int
                || zval_get_type(zv) as ::core::ffi::c_int == BOT as ::core::ffi::c_int)
            {
                if crate::zend_type_core::value_is_nonzero(first) {
                    first = 0 as ::core::ffi::c_int;
                    fprintf(
                        stderr,
                        b"\nSCCP Values for \"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    zend_dump_op_array_name(op_array);
                    fprintf(
                        stderr,
                        b"\":\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                fprintf(
                    stderr,
                    b"    #%d.\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                );
                zend_dump_var(
                    op_array,
                    IS_CV as uint8_t,
                    (*(*ssa).vars.offset(i as isize)).var as uint32_t,
                );
                fprintf(stderr, b" =\0" as *const u8 as *const ::core::ffi::c_char);
                scp_dump_value(zv);
                fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    removed_ops = (removed_ops as uint32_t)
        .wrapping_add(scdf_remove_unreachable_blocks(&raw mut sccp.scdf))
        as ::core::ffi::c_int as ::core::ffi::c_int;
    removed_ops += replace_constant_operands(&raw mut sccp);
    sccp_context_free(&raw mut sccp);
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
    return removed_ops;
}
#[inline]
unsafe extern "C" fn scdf_add_to_worklist(
    mut scdf: *mut scdf_ctx,
    mut var_num: ::core::ffi::c_int,
) {
    let mut ssa: *const zend_ssa = (*scdf).ssa;
    let mut var: *const zend_ssa_var = (*ssa).vars.offset(var_num as isize) as *mut zend_ssa_var;
    let mut use_0: ::core::ffi::c_int = 0;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut _var_num: ::core::ffi::c_int =
        var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next: ::core::ffi::c_int = 0;
    use_0 = (*var).use_chain;
    while use_0 >= 0 as ::core::ffi::c_int {
        next = zend_ssa_next_use((*ssa).ops, _var_num, use_0);
        zend_bitset_incl((*scdf).instr_worklist, use_0 as uint32_t);
        use_0 = next;
    }
    let mut _var_num_0: ::core::ffi::c_int =
        var.offset_from((*ssa).vars) as ::core::ffi::c_long as ::core::ffi::c_int;
    let mut next_phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    phi = (*var).phi_use_chain;
    while crate::zend_type_core::ptr_is_present(phi.is_null()) {
        next_phi = zend_ssa_next_use_phi(ssa, _var_num_0, phi);
        zend_bitset_incl((*scdf).phi_var_worklist, (*phi).ssa_var as uint32_t);
        phi = next_phi;
    }
}
#[inline]
unsafe extern "C" fn scdf_edge(
    mut cfg: *const zend_cfg,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
) -> uint32_t {
    let mut to_block: *const zend_basic_block = (*cfg).blocks.offset(to as isize);
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*to_block).predecessors_count {
        let mut edge: uint32_t = ((*to_block).predecessor_offset + i) as uint32_t;
        if *(*cfg).predecessors.offset(edge as isize) == from {
            return edge;
        }
        i += 1;
    }
    unreachable!();
}
#[inline]
unsafe extern "C" fn scdf_is_edge_feasible(
    mut scdf: *const scdf_ctx,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
) -> bool {
    let mut edge: uint32_t = scdf_edge(&raw mut (*(*scdf).ssa).cfg, from, to);
    return zend_bitset_in((*scdf).feasible_edges, edge);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
    let ref mut fresh6 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh6 = (*fresh6 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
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
