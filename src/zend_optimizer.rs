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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_get_property_info(
        ce: *const zend_class_entry,
        member: *mut zend_string,
        silent: ::core::ffi::c_int,
    ) -> *mut _zend_property_info;
    fn get_unary_op(opcode: ::core::ffi::c_int) -> unary_op_type;
    fn get_binary_op(opcode: ::core::ffi::c_int) -> binary_op_type;
    fn zend_recalc_live_ranges(
        op_array: *mut zend_op_array,
        needs_live_range_0: zend_needs_live_range_cb,
    );
    fn zend_dirname(path: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    fn zend_binary_op_produces_error(opcode: uint32_t, op1: *const zval, op2: *const zval) -> bool;
    fn zend_unary_op_produces_error(opcode: uint32_t, op: *const zval) -> bool;
    fn zend_try_ct_eval_cast(result: *mut zval, type_0: uint32_t, op1: *mut zval) -> bool;
    static mut module_registry: HashTable;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_build_call_graph(
        arena: *mut *mut zend_arena,
        script: *mut zend_script,
        call_graph: *mut zend_call_graph,
    );
    fn zend_analyze_call_graph(
        arena: *mut *mut zend_arena,
        script: *mut zend_script,
        call_graph: *mut zend_call_graph,
    );
    fn zend_build_call_map(
        arena: *mut *mut zend_arena,
        info: *mut zend_func_info,
        op_array: *const zend_op_array,
    ) -> *mut *mut zend_call_info;
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn zend_func_info_startup() -> zend_result;
    fn zend_func_info_shutdown() -> zend_result;
    fn zend_optimizer_get_persistent_constant(
        name: *mut zend_string,
        result: *mut zval,
        copy: ::core::ffi::c_int,
    ) -> bool;
    fn zend_optimizer_pass1(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimizer_pass3(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimize_func_calls(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimize_cfg(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimize_dfa(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_dfa_analyze_op_array(
        op_array: *mut zend_op_array,
        ctx: *mut zend_optimizer_ctx,
        ssa: *mut zend_ssa,
    ) -> zend_result;
    fn zend_dfa_optimize_op_array(
        op_array: *mut zend_op_array,
        ctx: *mut zend_optimizer_ctx,
        ssa: *mut zend_ssa,
        call_map: *mut *mut zend_call_info,
    );
    fn zend_optimize_temporary_variables(
        op_array: *mut zend_op_array,
        ctx: *mut zend_optimizer_ctx,
    );
    fn zend_optimizer_nop_removal(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimizer_compact_literals(op_array: *mut zend_op_array, ctx: *mut zend_optimizer_ctx);
    fn zend_optimizer_compact_vars(op_array: *mut zend_op_array);
    fn zend_dump_op_array(
        op_array: *const zend_op_array,
        dump_flags: uint32_t,
        msg: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_void,
    );
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
    fn zend_init_func_return_info(
        op_array: *const zend_op_array,
        script: *const zend_script,
        ret: *mut zend_ssa_var_info,
    );
    fn zend_vm_set_opcode_handler(opcode: *mut zend_op);
    fn zend_vm_set_opcode_handler_ex(
        opcode: *mut zend_op,
        op1_info: uint32_t,
        op2_info: uint32_t,
        res_info: uint32_t,
    );
    static mut core_globals: _php_core_globals;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type intptr_t = isize;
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
pub type unary_op_type = Option<unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result>;
pub type binary_op_type =
    Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_needs_live_range_cb =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut zend_op) -> bool>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
pub type zend_optimizer_pass_t =
    Option<unsafe extern "C" fn(*mut zend_script, *mut ::core::ffi::c_void) -> ()>;
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_optimizer_ctx {
    pub arena: *mut zend_arena,
    pub script: *mut zend_script,
    pub constants: *mut HashTable,
    pub optimization_level: zend_long,
    pub debug_level: zend_long,
}
pub type zend_op_array_func_t =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub pass: [zend_optimizer_pass_t; 32],
    pub last: ::core::ffi::c_int,
}
pub type zend_func_info = _zend_func_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_func_info {
    pub num: ::core::ffi::c_int,
    pub flags: uint32_t,
    pub ssa: zend_ssa,
    pub caller_info: *mut zend_call_info,
    pub callee_info: *mut zend_call_info,
    pub call_map: *mut *mut zend_call_info,
    pub return_info: zend_ssa_var_info,
}
pub type zend_ssa_var_info = _zend_ssa_var_info;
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
pub type zend_ssa_range = _zend_ssa_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}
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
pub type zend_ssa = _zend_ssa;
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
pub type zend_ssa_var = _zend_ssa_var;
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
pub type zend_ssa_phi = _zend_ssa_phi;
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
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_ssa_pi_constraint {
    pub range: zend_ssa_range_constraint,
    pub type_0: zend_ssa_type_constraint,
}
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_type_constraint {
    pub type_mask: uint32_t,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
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
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;
pub const NEG_UNKNOWN: _zend_ssa_negative_lat = 5;
pub const NEG_USE_GT: _zend_ssa_negative_lat = 4;
pub const NEG_USE_LT: _zend_ssa_negative_lat = 3;
pub const NEG_INVARIANT: _zend_ssa_negative_lat = 2;
pub const NEG_INIT: _zend_ssa_negative_lat = 1;
pub const NEG_NONE: _zend_ssa_negative_lat = 0;
pub type zend_ssa_op = _zend_ssa_op;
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
pub type zend_ssa_block = _zend_ssa_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_block {
    pub phis: *mut zend_ssa_phi,
}
pub type zend_cfg = _zend_cfg;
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
pub type zend_basic_block = _zend_basic_block;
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
pub type zend_call_graph = _zend_call_graph;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_graph {
    pub op_arrays_count: ::core::ffi::c_int,
    pub op_arrays: *mut *mut zend_op_array,
    pub func_infos: *mut zend_func_info,
}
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
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_ALIAS_PTR: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_WRONG_PROPERTY_INFO: *mut _zend_property_info =
    -(1 as ::core::ffi::c_int) as intptr_t as *mut _zend_property_info;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_PRELOADED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_PPP_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC | ZEND_ACC_PROTECTED | ZEND_ACC_PRIVATE;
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
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const IS_SMART_BRANCH_JMPZ: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const IS_SMART_BRANCH_JMPNZ: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_EXTRA_VALUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SELF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_PARENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_STATIC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_EVAL_CODE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_FLAGS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_ISEMPTY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_ON_RETURN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_RETURNS_FUNCTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_COMPILE_WITH_FILE_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37 as ::core::ffi::c_int;
pub const ZEND_PRE_INC_STATIC_PROP: ::core::ffi::c_int = 38;
pub const ZEND_PRE_DEC_STATIC_PROP: ::core::ffi::c_int = 39;
pub const ZEND_POST_INC_STATIC_PROP: ::core::ffi::c_int = 40;
pub const ZEND_POST_DEC_STATIC_PROP: ::core::ffi::c_int = 41;
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43 as ::core::ffi::c_int;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44 as ::core::ffi::c_int;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_CASE: ::core::ffi::c_int = 48;
pub const ZEND_CHECK_VAR: ::core::ffi::c_int = 49 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56;
pub const ZEND_INIT_FCALL_BY_NAME: ::core::ffi::c_int = 59 as ::core::ffi::c_int;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_UNSET_VAR: ::core::ffi::c_int = 74;
pub const ZEND_UNSET_DIM: ::core::ffi::c_int = 75;
pub const ZEND_UNSET_OBJ: ::core::ffi::c_int = 76;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_R: ::core::ffi::c_int = 80;
pub const ZEND_FETCH_DIM_R: ::core::ffi::c_int = 81;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82;
pub const ZEND_FETCH_W: ::core::ffi::c_int = 83;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84;
pub const ZEND_FETCH_OBJ_W: ::core::ffi::c_int = 85;
pub const ZEND_FETCH_RW: ::core::ffi::c_int = 86;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87;
pub const ZEND_FETCH_OBJ_RW: ::core::ffi::c_int = 88;
pub const ZEND_FETCH_IS: ::core::ffi::c_int = 89;
pub const ZEND_FETCH_DIM_IS: ::core::ffi::c_int = 90;
pub const ZEND_FETCH_OBJ_IS: ::core::ffi::c_int = 91;
pub const ZEND_FETCH_FUNC_ARG: ::core::ffi::c_int = 92;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93;
pub const ZEND_FETCH_OBJ_FUNC_ARG: ::core::ffi::c_int = 94;
pub const ZEND_FETCH_UNSET: ::core::ffi::c_int = 95;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96;
pub const ZEND_FETCH_OBJ_UNSET: ::core::ffi::c_int = 97;
pub const ZEND_FETCH_LIST_R: ::core::ffi::c_int = 98;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_FETCH_CLASS: ::core::ffi::c_int = 109;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111;
pub const ZEND_INIT_METHOD_CALL: ::core::ffi::c_int = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: ::core::ffi::c_int = 113;
pub const ZEND_ISSET_ISEMPTY_VAR: ::core::ffi::c_int = 114;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_DEFINED: ::core::ffi::c_int = 122;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_INIT_DYNAMIC_CALL: ::core::ffi::c_int = 128;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_ECHO: ::core::ffi::c_int = 136;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137;
pub const ZEND_INSTANCEOF: ::core::ffi::c_int = 138;
pub const ZEND_MAKE_REF: ::core::ffi::c_int = 140;
pub const ZEND_ISSET_ISEMPTY_PROP_OBJ: ::core::ffi::c_int = 148;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_ISSET_ISEMPTY_CV: ::core::ffi::c_int = 154;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_SEPARATE: ::core::ffi::c_int = 156;
pub const ZEND_FETCH_CLASS_NAME: ::core::ffi::c_int = 157;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_COPY_TMP: ::core::ffi::c_int = 167;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_FETCH_STATIC_PROP_R: ::core::ffi::c_int = 173;
pub const ZEND_FETCH_STATIC_PROP_W: ::core::ffi::c_int = 174;
pub const ZEND_FETCH_STATIC_PROP_RW: ::core::ffi::c_int = 175;
pub const ZEND_FETCH_STATIC_PROP_IS: ::core::ffi::c_int = 176;
pub const ZEND_FETCH_STATIC_PROP_FUNC_ARG: ::core::ffi::c_int = 177;
pub const ZEND_FETCH_STATIC_PROP_UNSET: ::core::ffi::c_int = 178;
pub const ZEND_UNSET_STATIC_PROP: ::core::ffi::c_int = 179;
pub const ZEND_ISSET_ISEMPTY_STATIC_PROP: ::core::ffi::c_int = 180;
pub const ZEND_FETCH_CLASS_CONSTANT: ::core::ffi::c_int = 181;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_IN_ARRAY: ::core::ffi::c_int = 189;
pub const ZEND_ARRAY_KEY_EXISTS: ::core::ffi::c_int = 194;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197 as ::core::ffi::c_int;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198 as ::core::ffi::c_int;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: ::core::ffi::c_int = 209;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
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
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_arena_create(mut size: size_t) -> *mut zend_arena {
    let mut arena: *mut zend_arena = (if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    }) as *mut zend_arena;
    (*arena).ptr = (arena as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<zend_arena>() as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    );
    (*arena).end = (arena as *mut ::core::ffi::c_char).offset(size as isize);
    (*arena).prev = ::core::ptr::null_mut::<zend_arena>();
    return arena;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_destroy(mut arena: *mut zend_arena) {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if crate::zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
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
unsafe extern "C" fn zend_vm_calc_used_stack(
    mut num_args: uint32_t,
    mut func: *mut zend_function,
) -> uint32_t {
    let mut used_stack: uint32_t = (ZEND_CALL_FRAME_SLOT as uint32_t)
        .wrapping_add(num_args)
        .wrapping_add((*func).common.T);
    if (crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        used_stack = used_stack.wrapping_add(((*func).op_array.last_var as uint32_t).wrapping_sub(
            (if (*func).op_array.num_args < num_args {
                (*func).op_array.num_args
            } else {
                num_args
            }),
        ));
    }
    return (used_stack as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
}
pub const ZEND_OPTIMIZER_PASS_1: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_3: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_4: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_5: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_6: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_7: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_9: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_10: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_11: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_12: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_13: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_DUMP_AFTER_PASS_1: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_1;
pub const ZEND_DUMP_AFTER_PASS_3: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_3;
pub const ZEND_DUMP_AFTER_PASS_4: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_4;
pub const ZEND_DUMP_AFTER_PASS_5: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_5;
pub const ZEND_DUMP_AFTER_PASS_6: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_6;
pub const ZEND_DUMP_AFTER_PASS_7: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_7;
pub const ZEND_DUMP_AFTER_PASS_9: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_9;
pub const ZEND_DUMP_AFTER_PASS_10: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_10;
pub const ZEND_DUMP_AFTER_PASS_11: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_11;
pub const ZEND_DUMP_AFTER_PASS_13: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_13;
pub const ZEND_DUMP_BEFORE_OPTIMIZER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_DUMP_AFTER_OPTIMIZER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_MAX_REGISTERED_PASSES: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
#[no_mangle]
pub static mut zend_optimizer_registered_passes: C2RustUnnamed_15 = C2RustUnnamed_15 {
    pass: [
        None, None, None, None, None, None, None, None, None, None, None, None, None, None, None,
        None, None, None, None, None, None, None, None, None, None, None, None, None, None, None,
        None, None,
    ],
    last: 0 as ::core::ffi::c_int,
};
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_collect_constant(
    mut ctx: *mut zend_optimizer_ctx,
    mut name: *mut zval,
    mut value: *mut zval,
) {
    if crate::zend_type_core::ptr_is_absent((*ctx).constants.is_null()) {
        (*ctx).constants = zend_arena_alloc(
            &raw mut (*ctx).arena,
            ::core::mem::size_of::<HashTable>() as size_t,
        ) as *mut HashTable;
        _zend_hash_init(
            (*ctx).constants,
            16 as uint32_t,
            Some(zval_ptr_dtor_nogc as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    if !zend_hash_add(
        (*ctx).constants,
        (*name).value.str_0 as *mut zend_string,
        value as *mut zval,
    )
    .is_null()
    {
        let mut _pz: *mut zval = value;
        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_eval_binary_op(
    mut result: *mut zval,
    mut opcode: uint8_t,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    if zend_binary_op_produces_error(opcode as uint32_t, op1, op2) {
        return FAILURE;
    }
    let mut binary_op: binary_op_type = get_binary_op(opcode as ::core::ffi::c_int);
    return binary_op.expect("non-null function pointer")(result, op1, op2);
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_eval_unary_op(
    mut result: *mut zval,
    mut opcode: uint8_t,
    mut op1: *mut zval,
) -> zend_result {
    let mut unary_op: unary_op_type = get_unary_op(opcode as ::core::ffi::c_int);
    if unary_op.is_some() {
        if zend_unary_op_produces_error(opcode as uint32_t, op1) {
            return FAILURE;
        }
        return unary_op.expect("non-null function pointer")(result, op1);
    } else {
        if zval_get_type(op1) as ::core::ffi::c_int == IS_DOUBLE
            && crate::zend_type_core::value_is_nonzero((*op1).value.dval.is_nan() as i32)
        {
            return FAILURE;
        }
        (*result).u1.type_info = (if crate::zend_type_core::value_is_nonzero(zend_is_true(op1) as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return SUCCESS;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_eval_cast(
    mut result: *mut zval,
    mut type_0: uint32_t,
    mut op1: *mut zval,
) -> zend_result {
    if zend_try_ct_eval_cast(result, type_0, op1) {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_eval_strlen(
    mut result: *mut zval,
    mut op1: *const zval,
) -> zend_result {
    if zval_get_type(op1) as ::core::ffi::c_int != IS_STRING {
        return FAILURE;
    }
    let mut __z: *mut zval = result;
    (*__z).value.lval = (*(*op1).value.str_0).len as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_eval_special_func_call(
    mut result: *mut zval,
    mut name: *mut zend_string,
    mut arg: *mut zend_string,
) -> zend_result {
    if zend_string_equals_cstr(
        name,
        b"function_exists\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            name,
            b"is_callable\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        let mut lc_name: *mut zend_string = zend_string_tolower(arg);
        let mut func: *mut zend_internal_function =
            zend_hash_find_ptr(executor_globals.function_table, lc_name as *mut zend_string)
                as *mut zend_internal_function;
        zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        if crate::zend_type_core::ptr_is_present(func.is_null())
            && (*func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION
            && (*(*func).module).type_0 as ::core::ffi::c_int == MODULE_PERSISTENT
        {
            (*result).u1.type_info = IS_TRUE as uint32_t;
            return SUCCESS;
        }
        return FAILURE;
    }
    if zend_string_equals_cstr(
        name,
        b"extension_loaded\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        let mut lc_name_0: *mut zend_string = zend_string_tolower(arg);
        let mut m: *mut zend_module_entry =
            zend_hash_find_ptr(&raw mut module_registry, lc_name_0 as *mut zend_string)
                as *mut zend_module_entry;
        zend_string_release_ex(lc_name_0 as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        if crate::zend_type_core::ptr_is_absent(m.is_null()) {
            if core_globals.enable_dl {
                return FAILURE;
            }
            (*result).u1.type_info = IS_FALSE as uint32_t;
            return SUCCESS;
        }
        if (*m).type_0 as ::core::ffi::c_int == MODULE_PERSISTENT {
            (*result).u1.type_info = IS_TRUE as uint32_t;
            return SUCCESS;
        }
        return FAILURE;
    }
    if zend_string_equals_cstr(
        name,
        b"constant\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return (if zend_optimizer_get_persistent_constant(arg, result, 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
            != 0
        {
            SUCCESS as ::core::ffi::c_int
        } else {
            FAILURE as ::core::ffi::c_int
        }) as zend_result;
    }
    if zend_string_equals_cstr(
        name,
        b"dirname\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        if !(*(&raw mut (*arg).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32)
        {
            return FAILURE;
        }
        let mut dirname: *mut zend_string = zend_string_init(
            &raw mut (*arg).val as *mut ::core::ffi::c_char,
            (*arg).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*dirname).len = zend_dirname(
            &raw mut (*dirname).val as *mut ::core::ffi::c_char,
            (*dirname).len,
        );
        if *(&raw mut (*dirname).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
        {
            let mut __z: *mut zval = result;
            let mut __s: *mut zend_string = dirname;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            return SUCCESS;
        }
        zend_string_release_ex(dirname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        return FAILURE;
    }
    if zend_string_equals_cstr(
        name,
        b"ini_get\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        let mut ini_entry: *mut zend_ini_entry =
            zend_hash_find_ptr(executor_globals.ini_directives, arg as *mut zend_string)
                as *mut zend_ini_entry;
        if crate::zend_type_core::ptr_is_absent(ini_entry.is_null()) {
            if core_globals.enable_dl {
                return FAILURE;
            }
            (*result).u1.type_info = IS_FALSE as uint32_t;
        } else if (*ini_entry).modifiable as ::core::ffi::c_int != ZEND_INI_SYSTEM {
            return FAILURE;
        } else if crate::zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
            let mut __z_0: *mut zval = result;
            let mut __s_0: *mut zend_string = (*ini_entry).value;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s_0).gc);
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else {
            let mut __z_1: *mut zval = result;
            let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_collected_constant(
    mut constants: *mut HashTable,
    mut name: *mut zval,
    mut value: *mut zval,
) -> bool {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    val = zend_hash_find(constants, (*name).value.str_0 as *mut zend_string) as *mut zval;
    if crate::zend_type_core::ptr_is_present(val.is_null()) {
        let mut _z1: *mut zval = value;
        let mut _z2: *const zval = val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_convert_to_free_op1(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
) {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
        (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
        (*opline).op2_type = IS_UNUSED as uint8_t;
        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).result_type = IS_UNUSED as uint8_t;
        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).extended_value = 0 as uint32_t;
    } else if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
        (*opline).opcode = ZEND_FREE as uint8_t;
        (*opline).op2_type = IS_UNUSED as uint8_t;
        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).result_type = IS_UNUSED as uint8_t;
        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).extended_value = 0 as uint32_t;
    } else {
        zval_ptr_dtor_nogc(
            (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
        );
        (*(*op_array).literals.offset((*opline).op1.constant as isize))
            .u1
            .type_info = IS_NULL as uint32_t;
        (*opline).opcode = ZEND_NOP as uint8_t;
        (*opline).op1_type = IS_UNUSED as uint8_t;
        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).op2_type = IS_UNUSED as uint8_t;
        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).result_type = IS_UNUSED as uint8_t;
        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_add_literal(
    mut op_array: *mut zend_op_array,
    mut zv: *const zval,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = (*op_array).last_literal;
    (*op_array).last_literal += 1;
    (*op_array).literals = _erealloc(
        (*op_array).literals as *mut ::core::ffi::c_void,
        ((*op_array).last_literal as size_t).wrapping_mul(::core::mem::size_of::<zval>() as size_t),
    ) as *mut zval;
    let mut _z1: *mut zval = (*op_array).literals.offset(i as isize) as *mut zval;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*(*op_array).literals.offset(i as isize)).u2.extra = 0 as uint32_t;
    return i;
}
#[inline]
unsafe extern "C" fn zend_optimizer_add_literal_string(
    mut op_array: *mut zend_op_array,
    mut str: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut zv;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_string_hash_val(str as *mut zend_string);
    return zend_optimizer_add_literal(op_array, &raw mut zv);
}
#[inline]
unsafe extern "C" fn drop_leading_backslash(mut val: *mut zval) {
    if *(&raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\\' as i32
    {
        let mut str: *mut zend_string = zend_string_init(
            (&raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*(*val).value.str_0).len.wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zval_ptr_dtor_nogc(val as *mut zval);
        let mut __z: *mut zval = val;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    }
}
#[inline]
unsafe extern "C" fn alloc_cache_slots(
    mut op_array: *mut zend_op_array,
    mut num: uint32_t,
) -> uint32_t {
    let mut ret: uint32_t = (*op_array).cache_size as uint32_t;
    (*op_array).cache_size = ((*op_array).cache_size as ::core::ffi::c_ulong).wrapping_add(
        (num as usize).wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            as ::core::ffi::c_ulong,
    ) as ::core::ffi::c_int as ::core::ffi::c_int;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_update_op1_const(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut val: *mut zval,
) -> bool {
    let mut current_block_129: u64;
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_OP_DATA => {
            match (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
            {
                ZEND_ASSIGN_OBJ_REF | ZEND_ASSIGN_STATIC_PROP_REF => {
                    return 0 as ::core::ffi::c_int != 0;
                }
                _ => {}
            }
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            current_block_129 = 15417752026496523887;
        }
        ZEND_FREE | ZEND_CHECK_VAR => {
            (*opline).opcode = ZEND_NOP as uint8_t;
            (*opline).op1_type = IS_UNUSED as uint8_t;
            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
            (*opline).op2_type = IS_UNUSED as uint8_t;
            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
            (*opline).result_type = IS_UNUSED as uint8_t;
            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
            zval_ptr_dtor_nogc(val as *mut zval);
            return 1 as ::core::ffi::c_int != 0;
        }
        ZEND_SEND_VAR_EX
        | ZEND_SEND_FUNC_ARG
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_LIST_W
        | ZEND_ASSIGN_DIM
        | ZEND_RETURN_BY_REF
        | ZEND_INSTANCEOF
        | ZEND_MAKE_REF
        | ZEND_SEPARATE
        | ZEND_SEND_VAR_NO_REF
        | ZEND_SEND_VAR_NO_REF_EX => return 0 as ::core::ffi::c_int != 0,
        ZEND_CATCH => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).extended_value = alloc_cache_slots(op_array, 1 as uint32_t)
                | (*opline).extended_value & ZEND_LAST_CATCH as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            current_block_129 = 15417752026496523887;
        }
        ZEND_DEFINED => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).extended_value = alloc_cache_slots(op_array, 1 as uint32_t);
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            current_block_129 = 15417752026496523887;
        }
        ZEND_NEW => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).op2.num = alloc_cache_slots(op_array, 1 as uint32_t);
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            current_block_129 = 15417752026496523887;
        }
        ZEND_INIT_STATIC_METHOD_CALL => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            if (*opline).op2_type as ::core::ffi::c_int != IS_CONST {
                (*opline).result.num = alloc_cache_slots(op_array, 1 as uint32_t);
            }
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            current_block_129 = 15417752026496523887;
        }
        ZEND_FETCH_CLASS_CONSTANT => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            if (*opline).op2_type as ::core::ffi::c_int != IS_CONST {
                (*opline).extended_value = alloc_cache_slots(op_array, 1 as uint32_t);
            }
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            current_block_129 = 15417752026496523887;
        }
        ZEND_ASSIGN_OP | ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP => {
            current_block_129 = 15417752026496523887;
        }
        ZEND_ASSIGN_STATIC_PROP_OP
        | ZEND_ASSIGN_STATIC_PROP
        | ZEND_ASSIGN_STATIC_PROP_REF
        | ZEND_FETCH_STATIC_PROP_R
        | ZEND_FETCH_STATIC_PROP_W
        | ZEND_FETCH_STATIC_PROP_RW
        | ZEND_FETCH_STATIC_PROP_IS
        | ZEND_FETCH_STATIC_PROP_UNSET
        | ZEND_FETCH_STATIC_PROP_FUNC_ARG
        | ZEND_UNSET_STATIC_PROP
        | ZEND_ISSET_ISEMPTY_STATIC_PROP
        | ZEND_PRE_INC_STATIC_PROP
        | ZEND_PRE_DEC_STATIC_PROP
        | ZEND_POST_INC_STATIC_PROP
        | ZEND_POST_DEC_STATIC_PROP => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                && (((*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS as uint32_t) as usize)
                    .wrapping_add(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    == (*op_array).cache_size as usize
            {
                (*op_array).cache_size = ((*op_array).cache_size as ::core::ffi::c_ulong)
                    .wrapping_add(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize
                        as ::core::ffi::c_ulong)
                    as ::core::ffi::c_int
                    as ::core::ffi::c_int;
            } else {
                (*opline).extended_value = alloc_cache_slots(op_array, 3 as uint32_t)
                    | (*opline).extended_value & ZEND_FETCH_OBJ_FLAGS as uint32_t;
            }
            current_block_129 = 15417752026496523887;
        }
        ZEND_SEND_VAR => {
            (*opline).opcode = ZEND_SEND_VAL as uint8_t;
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            current_block_129 = 15417752026496523887;
        }
        ZEND_CASE => {
            (*opline).opcode = ZEND_IS_EQUAL as uint8_t;
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            current_block_129 = 15417752026496523887;
        }
        ZEND_CASE_STRICT => {
            (*opline).opcode = ZEND_IS_IDENTICAL as uint8_t;
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            current_block_129 = 15417752026496523887;
        }
        ZEND_VERIFY_RETURN_TYPE => return 0 as ::core::ffi::c_int != 0,
        ZEND_COPY_TMP | ZEND_FETCH_CLASS_NAME => return 0 as ::core::ffi::c_int != 0,
        ZEND_ECHO => {
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING
                && zend_optimizer_eval_cast(&raw mut zv, IS_STRING as uint32_t, val)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(val as *mut zval);
                val = &raw mut zv;
            }
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            if zval_get_type(val) as ::core::ffi::c_int == IS_STRING
                && (*(*val).value.str_0).len == 0 as size_t
            {
                (*opline).opcode = ZEND_NOP as uint8_t;
                (*opline).op1_type = IS_UNUSED as uint8_t;
                (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*opline).op2_type = IS_UNUSED as uint8_t;
                (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*opline).result_type = IS_UNUSED as uint8_t;
                (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                return 1 as ::core::ffi::c_int != 0;
            }
            current_block_129 = 15417752026496523887;
        }
        ZEND_CONCAT
        | ZEND_FAST_CONCAT
        | ZEND_FETCH_R
        | ZEND_FETCH_W
        | ZEND_FETCH_RW
        | ZEND_FETCH_IS
        | ZEND_FETCH_UNSET
        | ZEND_FETCH_FUNC_ARG
        | ZEND_ISSET_ISEMPTY_VAR
        | ZEND_UNSET_VAR => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            if (*opline).opcode as ::core::ffi::c_int == ZEND_CONCAT
                && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
            {
                (*opline).opcode = ZEND_FAST_CONCAT as uint8_t;
            }
            current_block_129 = 17464084123371344591;
        }
        _ => {
            current_block_129 = 17464084123371344591;
        }
    }
    match current_block_129 {
        17464084123371344591 => {
            (*opline).op1.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
        }
        _ => {}
    }
    (*opline).op1_type = IS_CONST as uint8_t;
    if zval_get_type((*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval)
        as ::core::ffi::c_int
        == IS_STRING
    {
        zend_string_hash_val(
            (*(*op_array).literals.offset((*opline).op1.constant as isize))
                .value
                .str_0 as *mut zend_string,
        );
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_update_op2_const(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut val: *mut zval,
) -> bool {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut current_block_146: u64;
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSIGN_REF | ZEND_FAST_CALL => return 0 as ::core::ffi::c_int != 0,
        ZEND_FETCH_CLASS | ZEND_INSTANCEOF => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            (*opline).extended_value = alloc_cache_slots(op_array, 1 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_INIT_FCALL_BY_NAME => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            (*opline).result.num = alloc_cache_slots(op_array, 1 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_ASSIGN_STATIC_PROP
        | ZEND_ASSIGN_STATIC_PROP_REF
        | ZEND_FETCH_STATIC_PROP_R
        | ZEND_FETCH_STATIC_PROP_W
        | ZEND_FETCH_STATIC_PROP_RW
        | ZEND_FETCH_STATIC_PROP_IS
        | ZEND_FETCH_STATIC_PROP_UNSET
        | ZEND_FETCH_STATIC_PROP_FUNC_ARG
        | ZEND_UNSET_STATIC_PROP
        | ZEND_ISSET_ISEMPTY_STATIC_PROP
        | ZEND_PRE_INC_STATIC_PROP
        | ZEND_PRE_DEC_STATIC_PROP
        | ZEND_POST_INC_STATIC_PROP
        | ZEND_POST_DEC_STATIC_PROP
        | ZEND_ASSIGN_STATIC_PROP_OP => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            drop_leading_backslash(val);
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            if (*opline).op1_type as ::core::ffi::c_int != IS_CONST {
                (*opline).extended_value = alloc_cache_slots(op_array, 1 as uint32_t)
                    | (*opline).extended_value
                        & (ZEND_RETURNS_FUNCTION | ZEND_ISEMPTY | ZEND_FETCH_OBJ_FLAGS) as uint32_t;
            }
            current_block_146 = 14883390358315838856;
        }
        ZEND_INIT_FCALL => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_refcount_p(val) == 1 as uint32_t {
                zend_str_tolower(
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*val).value.str_0).len,
                );
            } else {
                let mut __z: *mut zval = &raw mut tmp;
                let mut __s: *mut zend_string =
                    zend_string_tolower((*val).value.str_0 as *mut zend_string);
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info =
                    (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                zval_ptr_dtor_nogc(val as *mut zval);
                val = &raw mut tmp;
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).result.num = alloc_cache_slots(op_array, 1 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_INIT_DYNAMIC_CALL => {
            if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                if !zend_memrchr(
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ':' as i32,
                    (*(*val).value.str_0).len,
                )
                .is_null()
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
                if zend_optimizer_classify_function(
                    (*val).value.str_0 as *mut zend_string,
                    (*opline).extended_value,
                ) != 0
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
                (*opline).opcode = ZEND_INIT_FCALL_BY_NAME as uint8_t;
                drop_leading_backslash(val);
                (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
                zend_optimizer_add_literal_string(
                    op_array,
                    zend_string_tolower((*val).value.str_0 as *mut zend_string),
                );
                (*opline).result.num = alloc_cache_slots(op_array, 1 as uint32_t);
            } else {
                (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            }
            current_block_146 = 14883390358315838856;
        }
        ZEND_INIT_METHOD_CALL => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            (*opline).result.num = alloc_cache_slots(op_array, 2 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_INIT_STATIC_METHOD_CALL => {
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                return 0 as ::core::ffi::c_int != 0;
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            zend_optimizer_add_literal_string(
                op_array,
                zend_string_tolower((*val).value.str_0 as *mut zend_string),
            );
            if (*opline).op1_type as ::core::ffi::c_int != IS_CONST {
                (*opline).result.num = alloc_cache_slots(op_array, 2 as uint32_t);
            }
            current_block_146 = 14883390358315838856;
        }
        ZEND_ASSIGN_OBJ
        | ZEND_ASSIGN_OBJ_REF
        | ZEND_FETCH_OBJ_R
        | ZEND_FETCH_OBJ_W
        | ZEND_FETCH_OBJ_RW
        | ZEND_FETCH_OBJ_IS
        | ZEND_FETCH_OBJ_UNSET
        | ZEND_FETCH_OBJ_FUNC_ARG
        | ZEND_UNSET_OBJ
        | ZEND_PRE_INC_OBJ
        | ZEND_PRE_DEC_OBJ
        | ZEND_POST_INC_OBJ
        | ZEND_POST_DEC_OBJ => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).extended_value = alloc_cache_slots(op_array, 3 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_ASSIGN_OBJ_OP => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline.offset(1 as ::core::ffi::c_int as isize)).extended_value =
                alloc_cache_slots(op_array, 3 as uint32_t);
            current_block_146 = 14883390358315838856;
        }
        ZEND_ISSET_ISEMPTY_PROP_OBJ => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            (*opline).extended_value = alloc_cache_slots(op_array, 3 as uint32_t)
                | (*opline).extended_value & ZEND_ISEMPTY as uint32_t;
            current_block_146 = 14883390358315838856;
        }
        ZEND_ASSIGN_DIM_OP
        | ZEND_ISSET_ISEMPTY_DIM_OBJ
        | ZEND_ASSIGN_DIM
        | ZEND_UNSET_DIM
        | ZEND_FETCH_DIM_R
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_IS
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_LIST_R
        | ZEND_FETCH_LIST_W => {
            if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                let mut index: zend_ulong = 0;
                if _zend_handle_numeric_str(
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*val).value.str_0).len,
                    &raw mut index,
                ) {
                    let mut __z_0: *mut zval = &raw mut tmp;
                    (*__z_0).value.lval = index as zend_long;
                    (*__z_0).u1.type_info = IS_LONG as uint32_t;
                    (*opline).op2.constant =
                        zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                    zend_string_hash_val((*val).value.str_0 as *mut zend_string);
                    zend_optimizer_add_literal(op_array, val);
                    (*(*op_array).literals.offset((*opline).op2.constant as isize))
                        .u2
                        .extra = ZEND_EXTRA_VALUE as uint32_t;
                    current_block_146 = 14883390358315838856;
                } else {
                    current_block_146 = 14027225908442187354;
                }
            } else {
                current_block_146 = 14027225908442187354;
            }
            match current_block_146 {
                14883390358315838856 => {}
                _ => {
                    (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
                    current_block_146 = 14883390358315838856;
                }
            }
        }
        ZEND_ADD_ARRAY_ELEMENT | ZEND_INIT_ARRAY => {
            if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                let mut index_0: zend_ulong = 0;
                if _zend_handle_numeric_str(
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*val).value.str_0).len,
                    &raw mut index_0,
                ) {
                    zval_ptr_dtor_nogc(val as *mut zval);
                    let mut __z_1: *mut zval = val;
                    (*__z_1).value.lval = index_0 as zend_long;
                    (*__z_1).u1.type_info = IS_LONG as uint32_t;
                }
            }
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
            current_block_146 = 14883390358315838856;
        }
        ZEND_ROPE_INIT | ZEND_ROPE_ADD | ZEND_ROPE_END | ZEND_CONCAT | ZEND_FAST_CONCAT => {
            if zval_get_type(val) as ::core::ffi::c_int >= IS_ARRAY {
                return 0 as ::core::ffi::c_int != 0;
            }
            if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(val as *mut zval);
            }
            if (*opline).opcode as ::core::ffi::c_int == ZEND_CONCAT
                && (*opline).op1_type as ::core::ffi::c_int == IS_CONST
            {
                (*opline).opcode = ZEND_FAST_CONCAT as uint8_t;
            }
            current_block_146 = 451671449430236761;
        }
        _ => {
            current_block_146 = 451671449430236761;
        }
    }
    match current_block_146 {
        451671449430236761 => {
            (*opline).op2.constant = zend_optimizer_add_literal(op_array, val) as uint32_t;
        }
        _ => {}
    }
    (*opline).op2_type = IS_CONST as uint8_t;
    if zval_get_type((*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval)
        as ::core::ffi::c_int
        == IS_STRING
    {
        zend_string_hash_val(
            (*(*op_array).literals.offset((*opline).op2.constant as isize))
                .value
                .str_0 as *mut zend_string,
        );
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_replace_by_const(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut type_0: uint8_t,
    mut var: uint32_t,
    mut val: *mut zval,
) -> bool {
    let mut end: *mut zend_op = (*op_array).opcodes.offset((*op_array).last as isize);
    while opline < end {
        if (*opline).op1_type as ::core::ffi::c_int == type_0 as ::core::ffi::c_int
            && (*opline).op1.var == var
        {
            match (*opline).opcode as ::core::ffi::c_int {
                ZEND_FETCH_LIST_R | ZEND_CASE | ZEND_CASE_STRICT | ZEND_SWITCH_LONG
                | ZEND_SWITCH_STRING | ZEND_MATCH | ZEND_MATCH_ERROR | ZEND_JMP_NULL => {
                    let mut end_0: *mut zend_op =
                        (*op_array).opcodes.offset((*op_array).last as isize);
                    while opline < end_0 {
                        if (*opline).op1_type as ::core::ffi::c_int == type_0 as ::core::ffi::c_int
                            && (*opline).op1.var == var
                        {
                            let mut is_last: bool = (*opline).opcode as ::core::ffi::c_int
                                != ZEND_FETCH_LIST_R
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_CASE
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_CASE_STRICT
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_SWITCH_LONG
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_SWITCH_STRING
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH_ERROR
                                && (*opline).opcode as ::core::ffi::c_int != ZEND_JMP_NULL
                                && ((*opline).opcode as ::core::ffi::c_int != ZEND_FREE
                                    || (*opline).extended_value != ZEND_FREE_ON_RETURN as uint32_t);
                            let mut _pz: *mut zval = val;
                            if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_addref_p(_pz as *mut zval);
                            }
                            if !zend_optimizer_update_op1_const(op_array, opline, val) {
                                zval_ptr_dtor(val as *mut zval);
                                return 0 as ::core::ffi::c_int != 0;
                            }
                            if is_last {
                                break;
                            }
                        }
                        opline = opline.offset(1);
                    }
                    zval_ptr_dtor_nogc(val as *mut zval);
                    return 1 as ::core::ffi::c_int != 0;
                }
                ZEND_VERIFY_RETURN_TYPE => {
                    let mut ret_info: *mut zend_arg_info = (*op_array)
                        .arg_info
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    if !((*ret_info).type_0.type_mask
                        & (1 as uint32_t) << zval_get_type(val) as ::core::ffi::c_int
                        != 0 as uint32_t)
                        || crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
                    {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    loop {
                        opline = opline.offset(1);
                        if !((*opline).opcode as ::core::ffi::c_int != ZEND_RETURN
                            && (*opline).opcode as ::core::ffi::c_int != ZEND_RETURN_BY_REF)
                        {
                            break;
                        }
                    }
                }
                _ => {}
            }
            return zend_optimizer_update_op1_const(op_array, opline, val);
        }
        if (*opline).op2_type as ::core::ffi::c_int == type_0 as ::core::ffi::c_int
            && (*opline).op2.var == var
        {
            return zend_optimizer_update_op2_const(op_array, opline, val);
        }
        opline = opline.offset(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_migrate_jump(
    mut op_array: *mut zend_op_array,
    mut new_opline: *mut zend_op,
    mut opline: *mut zend_op,
) {
    match (*new_opline).opcode as ::core::ffi::c_int {
        ZEND_JMP | ZEND_FAST_CALL => {
            (*new_opline).op1.jmp_offset = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op
                as *mut ::core::ffi::c_char)
                .offset_from(new_opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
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
            (*new_opline).op2.jmp_offset = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op
                as *mut ::core::ffi::c_char)
                .offset_from(new_opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            (*new_opline).extended_value = ((*op_array).opcodes.offset(
                ((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as isize,
            ) as *mut zend_op
                as *mut ::core::ffi::c_char)
                .offset_from(new_opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        ZEND_CATCH => {
            if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                (*new_opline).op2.jmp_offset =
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op as *mut ::core::ffi::c_char)
                        .offset_from(new_opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as uint32_t;
            }
        }
        ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
            let mut jumptable: *mut HashTable =
                (*(*op_array).literals.offset((*opline).op2.constant as isize))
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
                    (*zv).value.lval = ((*op_array).opcodes.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*zv).value.lval as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as *mut zend_op
                        as *mut ::core::ffi::c_char)
                        .offset_from(new_opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as zend_long;
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            (*new_opline).extended_value = ((*op_array).opcodes.offset(
                ((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as isize,
            ) as *mut zend_op
                as *mut ::core::ffi::c_char)
                .offset_from(new_opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_shift_jump(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut shiftlist: *mut uint32_t,
) {
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_JMP | ZEND_FAST_CALL => {
            (*opline).op1.jmp_offset = (((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op)
                .offset(
                    -(*shiftlist.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as isize),
                ) as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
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
            (*opline).op2.jmp_offset = (((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                as *mut zend_op)
                .offset(
                    -(*shiftlist.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as isize),
                ) as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        ZEND_CATCH => {
            if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                (*opline).op2.jmp_offset = (((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset(
                        -(*shiftlist.offset(
                            ((opline as *mut ::core::ffi::c_char)
                                .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as isize),
                    ) as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
            }
        }
        ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            (*opline).extended_value = ((*op_array).opcodes.offset(
                (((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    - *shiftlist.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as ::core::ffi::c_long) as isize,
            ) as *mut zend_op as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
            let mut jumptable: *mut HashTable =
                (*(*op_array).literals.offset((*opline).op2.constant as isize))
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
                    (*zv).value.lval = ((*op_array).opcodes.offset(
                        (((opline as *mut ::core::ffi::c_char)
                            .offset((*zv).value.lval as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long
                            - *shiftlist.offset(
                                ((opline as *mut ::core::ffi::c_char)
                                    .offset((*zv).value.lval as ::core::ffi::c_int as isize)
                                    as *mut zend_op)
                                    .offset_from((*op_array).opcodes)
                                    as ::core::ffi::c_long as isize,
                            ) as ::core::ffi::c_long) as isize,
                    ) as *mut zend_op
                        as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as zend_long;
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            (*opline).extended_value = ((*op_array).opcodes.offset(
                (((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    - *shiftlist.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as ::core::ffi::c_long) as isize,
            ) as *mut zend_op as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        _ => {}
    };
}
unsafe extern "C" fn zend_optimizer_ignore_class(
    mut ce_zv: *mut zval,
    mut filename: *mut zend_string,
) -> bool {
    let mut ce: *mut zend_class_entry = (*ce_zv).value.ptr as *mut zend_class_entry;
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_PRELOADED as uint32_t) {
        if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_WITH_FILE_CACHE as uint32_t) {
            return true_0 != 0;
        }
        let mut ce_bucket: *mut Bucket =
            (ce_zv as uintptr_t).wrapping_sub(0 as uintptr_t) as *mut Bucket;
        let mut offset: size_t = ce_bucket
            .offset_from((*executor_globals.class_table).c2rust_unnamed.arData)
            as ::core::ffi::c_long as size_t;
        if offset < executor_globals.persistent_classes_count as size_t {
            return false_0 != 0;
        }
    }
    return (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS
        && (crate::zend_type_core::ptr_is_absent((*ce).info.user.filename.is_null()) || (*ce).info.user.filename != filename);
}
unsafe extern "C" fn zend_optimizer_ignore_function(
    mut fbc_zv: *mut zval,
    mut filename: *mut zend_string,
) -> bool {
    let mut fbc: *mut zend_function = (*fbc_zv).value.ptr as *mut zend_function;
    if (*fbc).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        return false_0 != 0;
    } else if (*fbc).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        if crate::zend_type_core::flags_any_set((*fbc).op_array.fn_flags, ZEND_ACC_PRELOADED as uint32_t) {
            if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_WITH_FILE_CACHE as uint32_t) {
                return true_0 != 0;
            }
            let mut fbc_bucket: *mut Bucket =
                (fbc_zv as uintptr_t).wrapping_sub(0 as uintptr_t) as *mut Bucket;
            let mut offset: size_t = fbc_bucket
                .offset_from((*executor_globals.function_table).c2rust_unnamed.arData)
                as ::core::ffi::c_long as size_t;
            if offset < executor_globals.persistent_functions_count as size_t {
                return false_0 != 0;
            }
        }
        return crate::zend_type_core::ptr_is_absent((*fbc).op_array.filename.is_null()) || (*fbc).op_array.filename != filename;
    } else {
        return true_0 != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_class_entry(
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut lcname: *mut zend_string,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = (if crate::zend_type_core::ptr_is_present(script.is_null()) {
        zend_hash_find_ptr(&raw const (*script).class_table, lcname as *mut zend_string)
    } else {
        NULL_0
    }) as *mut zend_class_entry;
    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
        return ce;
    }
    let mut ce_zv: *mut zval =
        zend_hash_find(compiler_globals.class_table, lcname as *mut zend_string) as *mut zval;
    if crate::zend_type_core::ptr_is_present(ce_zv.is_null())
        && !zend_optimizer_ignore_class(
            ce_zv,
            (if crate::zend_type_core::ptr_is_present(op_array.is_null()) {
                (*op_array).filename
            } else {
                ::core::ptr::null_mut::<zend_string>()
            }),
        )
    {
        return (*ce_zv).value.ptr as *mut zend_class_entry;
    }
    if crate::zend_type_core::ptr_is_present(op_array.is_null())
        && crate::zend_type_core::ptr_is_present((*op_array).scope.is_null())
        && ((*(*(*op_array).scope).name).len == (*lcname).len
            && zend_binary_strcasecmp(
                &raw mut (*(*(*op_array).scope).name).val as *mut ::core::ffi::c_char,
                (*(*(*op_array).scope).name).len,
                &raw mut (*lcname).val as *mut ::core::ffi::c_char,
                (*lcname).len,
            ) == 0)
    {
        return (*op_array).scope;
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_class_entry_from_op1(
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
) -> *mut zend_class_entry {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        let mut op1: *mut zval = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
            (opline as *mut ::core::ffi::c_char).offset((*opline).op1.constant as int32_t as isize)
                as *mut zval
        } else {
            (*op_array).literals.offset((*opline).op1.constant as isize)
        };
        if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING {
            return zend_optimizer_get_class_entry(
                script,
                op_array,
                (*op1.offset(1 as ::core::ffi::c_int as isize)).value.str_0 as *mut zend_string,
            );
        }
    } else if (*opline).op1_type as ::core::ffi::c_int == IS_UNUSED
        && crate::zend_type_core::ptr_is_present((*op_array).scope.is_null())
        && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
        && crate::zend_type_core::flags_are_clear((*(*op_array).scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
        && ((*opline).op1.num & ZEND_FETCH_CLASS_MASK as uint32_t
            == ZEND_FETCH_CLASS_SELF as uint32_t
            || (*opline).op1.num & ZEND_FETCH_CLASS_MASK as uint32_t
                == ZEND_FETCH_CLASS_STATIC as uint32_t
                && crate::zend_type_core::flags_any_set((*(*op_array).scope).ce_flags, ZEND_ACC_FINAL as uint32_t))
    {
        return (*op_array).scope;
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_fetch_class_const_info(
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut is_prototype: *mut bool,
) -> *const zend_class_constant {
    let mut ce: *const zend_class_entry = ::core::ptr::null::<zend_class_entry>();
    let mut is_static_reference: bool = false_0 != 0;
    if crate::zend_type_core::ptr_is_absent(opline.is_null())
        || crate::zend_type_core::ptr_is_absent(op_array.is_null())
        || (*opline).op2_type as ::core::ffi::c_int != IS_CONST
        || zval_get_type(
            (if (*op_array).fn_flags
                & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op2.constant as isize)
            }),
        ) as ::core::ffi::c_int
            != IS_STRING
    {
        return ::core::ptr::null::<zend_class_constant>();
    }
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        let mut op1: *mut zval = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
            (opline as *mut ::core::ffi::c_char).offset((*opline).op1.constant as int32_t as isize)
                as *mut zval
        } else {
            (*op_array).literals.offset((*opline).op1.constant as isize)
        };
        if zval_get_type(op1) as ::core::ffi::c_int == IS_STRING {
            if crate::zend_type_core::ptr_is_present(script.is_null()) {
                ce = zend_optimizer_get_class_entry(
                    script,
                    op_array,
                    (*op1.offset(1 as ::core::ffi::c_int as isize)).value.str_0 as *mut zend_string,
                );
            } else {
                let mut ce_zv: *mut zval = zend_hash_find(
                    executor_globals.class_table,
                    (*op1.offset(1 as ::core::ffi::c_int as isize)).value.str_0 as *mut zend_string,
                ) as *mut zval;
                if crate::zend_type_core::ptr_is_present(ce_zv.is_null()) && !zend_optimizer_ignore_class(ce_zv, (*op_array).filename) {
                    ce = (*ce_zv).value.ptr as *const zend_class_entry;
                }
            }
        }
    } else if (*opline).op1_type as ::core::ffi::c_int == IS_UNUSED
        && crate::zend_type_core::ptr_is_present((*op_array).scope.is_null())
        && crate::zend_type_core::flags_are_clear((*(*op_array).scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
        && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
    {
        let mut fetch_type: ::core::ffi::c_int =
            ((*opline).op1.num & ZEND_FETCH_CLASS_MASK as uint32_t) as ::core::ffi::c_int;
        if fetch_type == ZEND_FETCH_CLASS_SELF {
            ce = (*op_array).scope;
        } else if fetch_type == ZEND_FETCH_CLASS_STATIC {
            ce = (*op_array).scope;
            is_static_reference = true_0 != 0;
        } else if fetch_type == ZEND_FETCH_CLASS_PARENT {
            if crate::zend_type_core::flags_any_set((*(*op_array).scope).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                ce = (*(*op_array).scope).c2rust_unnamed.parent;
            }
        }
    }
    if crate::zend_type_core::ptr_is_absent(ce.is_null()) || crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        return ::core::ptr::null::<zend_class_constant>();
    }
    let mut const_info: *mut zend_class_constant = zend_hash_find_ptr(
        &raw const (*ce).constants_table,
        (*if (*op_array).fn_flags
            & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            (opline as *mut ::core::ffi::c_char).offset((*opline).op2.constant as int32_t as isize)
                as *mut zval
        } else {
            (*op_array).literals.offset((*opline).op2.constant as isize)
        })
        .value
        .str_0 as *mut zend_string,
    ) as *mut zend_class_constant;
    if crate::zend_type_core::ptr_is_absent(const_info.is_null()) {
        return ::core::ptr::null::<zend_class_constant>();
    }
    if crate::zend_type_core::flags_any_set((*const_info).value.u2.constant_flags, ZEND_ACC_DEPRECATED as uint32_t)
        || (*const_info).value.u2.constant_flags & ZEND_ACC_PPP_MASK as uint32_t
            != ZEND_ACC_PUBLIC as uint32_t
            && (*const_info).ce != (*op_array).scope
    {
        return ::core::ptr::null::<zend_class_constant>();
    }
    *is_prototype = crate::zend_type_core::value_is_nonzero(is_static_reference as ::core::ffi::c_int)
        && crate::zend_type_core::flags_are_clear((*(*const_info).ce).ce_flags, ZEND_ACC_FINAL as uint32_t)
        && crate::zend_type_core::flags_are_clear((*const_info).value.u2.constant_flags, ZEND_ACC_FINAL as uint32_t);
    return const_info;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_called_func(
    mut script: *mut zend_script,
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut is_prototype: *mut bool,
) -> *mut zend_function {
    *is_prototype = 0 as ::core::ffi::c_int != 0;
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_INIT_FCALL => {
            let mut function_name: *mut zend_string = (*if (*op_array).fn_flags
                & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op2.constant as isize)
            })
            .value
            .str_0 as *mut zend_string;
            let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
            let mut func_zv: *mut zval = ::core::ptr::null_mut::<zval>();
            if crate::zend_type_core::ptr_is_present(script.is_null()) && {
                func = zend_hash_find_ptr(
                    &raw mut (*script).function_table,
                    function_name as *mut zend_string,
                ) as *mut zend_function;
                crate::zend_type_core::ptr_is_present(func.is_null())
            } {
                return func;
            } else {
                func_zv = zend_hash_find(
                    executor_globals.function_table,
                    function_name as *mut zend_string,
                ) as *mut zval;
                if crate::zend_type_core::ptr_is_present(func_zv.is_null()) {
                    if !zend_optimizer_ignore_function(func_zv, (*op_array).filename) {
                        return (*func_zv).value.ptr as *mut zend_function;
                    }
                }
            }
        }
        ZEND_INIT_FCALL_BY_NAME | ZEND_INIT_NS_FCALL_BY_NAME => {
            if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                && zval_get_type(
                    (if (*op_array).fn_flags
                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                        != 0
                    {
                        (opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array).literals.offset((*opline).op2.constant as isize)
                    }),
                ) as ::core::ffi::c_int
                    == IS_STRING
            {
                let mut function_name_0: *mut zval =
                    (if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                        (opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array).literals.offset((*opline).op2.constant as isize)
                    })
                    .offset(1 as ::core::ffi::c_int as isize);
                let mut func_0: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
                let mut func_zv_0: *mut zval = ::core::ptr::null_mut::<zval>();
                if crate::zend_type_core::ptr_is_present(script.is_null()) && {
                    func_0 = zend_hash_find_ptr(
                        &raw mut (*script).function_table,
                        (*function_name_0).value.str_0 as *mut zend_string,
                    ) as *mut zend_function;
                    crate::zend_type_core::ptr_is_present(func_0.is_null())
                } {
                    return func_0;
                } else {
                    func_zv_0 = zend_hash_find(
                        executor_globals.function_table,
                        (*function_name_0).value.str_0 as *mut zend_string,
                    ) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(func_zv_0.is_null()) {
                        if !zend_optimizer_ignore_function(func_zv_0, (*op_array).filename) {
                            return (*func_zv_0).value.ptr as *mut zend_function;
                        }
                    }
                }
            }
        }
        ZEND_INIT_STATIC_METHOD_CALL => {
            if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                && zval_get_type(
                    (if (*op_array).fn_flags
                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                        != 0
                    {
                        (opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array).literals.offset((*opline).op2.constant as isize)
                    }),
                ) as ::core::ffi::c_int
                    == IS_STRING
            {
                let mut ce: *mut zend_class_entry =
                    zend_optimizer_get_class_entry_from_op1(script, op_array, opline);
                if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                    let mut func_name: *mut zend_string = (*(if (*op_array).fn_flags
                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                        != 0
                    {
                        (opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array).literals.offset((*opline).op2.constant as isize)
                    })
                    .offset(1 as ::core::ffi::c_int as isize))
                    .value
                    .str_0
                        as *mut zend_string;
                    let mut fbc: *mut zend_function = zend_hash_find_ptr(
                        &raw mut (*ce).function_table,
                        func_name as *mut zend_string,
                    ) as *mut zend_function;
                    if crate::zend_type_core::ptr_is_present(fbc.is_null()) && crate::zend_type_core::flags_are_clear((*fbc).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
                    {
                        let mut is_public: bool =
                            crate::zend_type_core::flags_any_set((*fbc).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t);
                        let mut same_scope: bool = (*fbc).common.scope == (*op_array).scope;
                        if crate::zend_type_core::value_is_nonzero(is_public as ::core::ffi::c_int)
                            || crate::zend_type_core::value_is_nonzero(same_scope as ::core::ffi::c_int)
                        {
                            return fbc;
                        }
                    }
                }
            }
        }
        ZEND_INIT_METHOD_CALL => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_UNUSED
                && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                && zval_get_type(
                    (if (*op_array).fn_flags
                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                        != 0
                    {
                        (opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array).literals.offset((*opline).op2.constant as isize)
                    }),
                ) as ::core::ffi::c_int
                    == IS_STRING
                && crate::zend_type_core::ptr_is_present((*op_array).scope.is_null())
                && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                && crate::zend_type_core::flags_are_clear((*(*op_array).scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
            {
                let mut method_name: *mut zend_string = (*(if (*op_array).fn_flags
                    & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                    != 0
                {
                    (opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*opline).op2.constant as isize)
                })
                .offset(1 as ::core::ffi::c_int as isize))
                .value
                .str_0 as *mut zend_string;
                let mut fbc_0: *mut zend_function = zend_hash_find_ptr(
                    &raw mut (*(*op_array).scope).function_table,
                    method_name as *mut zend_string,
                ) as *mut zend_function;
                if crate::zend_type_core::ptr_is_present(fbc_0.is_null()) {
                    let mut is_private: bool =
                        crate::zend_type_core::flags_any_set((*fbc_0).common.fn_flags, ZEND_ACC_PRIVATE as uint32_t);
                    if is_private {
                        let mut same_scope_0: bool = (*fbc_0).common.scope == (*op_array).scope;
                        return if crate::zend_type_core::value_is_nonzero(same_scope_0 as ::core::ffi::c_int) {
                            fbc_0
                        } else {
                            ::core::ptr::null_mut::<zend_function>()
                        };
                    }
                    if crate::zend_type_core::flags_are_clear((*fbc_0).common.fn_flags, ZEND_ACC_FINAL as uint32_t)
                        && crate::zend_type_core::flags_are_clear((*(*fbc_0).common.scope).ce_flags, ZEND_ACC_FINAL as uint32_t)
                    {
                        *is_prototype = true_0 != 0;
                    }
                    return fbc_0;
                }
            }
        }
        ZEND_INIT_PARENT_PROPERTY_HOOK_CALL => {
            let mut scope: *mut zend_class_entry = (*op_array).scope;
            if crate::zend_type_core::flags_any_set((*scope).ce_flags, ZEND_ACC_LINKED as uint32_t)
                && crate::zend_type_core::ptr_is_present((*scope).c2rust_unnamed.parent.is_null())
            {
                let mut parent_scope: *mut zend_class_entry =
                    (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
                let mut prop_name: *mut zend_string = (*if (*op_array).fn_flags
                    & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                    != 0
                {
                    (opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*opline).op1.constant as isize)
                })
                .value
                .str_0 as *mut zend_string;
                let mut hook_kind: zend_property_hook_kind =
                    (*opline).op2.num as zend_property_hook_kind;
                let mut prop_info: *mut zend_property_info =
                    zend_get_property_info(parent_scope, prop_name, true_0)
                        as *mut zend_property_info;
                if crate::zend_type_core::ptr_is_present(prop_info.is_null())
                    && prop_info != ZEND_WRONG_PROPERTY_INFO
                    && crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_PRIVATE as uint32_t)
                    && crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null())
                {
                    let mut fbc_1: *mut zend_function =
                        *(*prop_info).hooks.offset(hook_kind as isize);
                    if crate::zend_type_core::ptr_is_present(fbc_1.is_null()) {
                        *is_prototype = false_0 != 0;
                        return fbc_1;
                    }
                }
            }
        }
        ZEND_NEW => {
            let mut ce_0: *mut zend_class_entry =
                zend_optimizer_get_class_entry_from_op1(script, op_array, opline);
            if crate::zend_type_core::ptr_is_present(ce_0.is_null()) && (*ce_0).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                return (*ce_0).constructor as *mut zend_function;
            }
        }
        _ => {}
    }
    return ::core::ptr::null_mut::<zend_function>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_classify_function(
    mut name: *mut zend_string,
    mut num_args: uint32_t,
) -> uint32_t {
    if zend_string_equals_cstr(
        name,
        b"extract\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"compact\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"get_defined_vars\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"db2_execute\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"func_num_args\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_VARARG as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"func_get_arg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_VARARG as uint32_t;
    } else if zend_string_equals_cstr(
        name,
        b"func_get_args\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        return ZEND_FUNC_VARARG as uint32_t;
    } else {
        return 0 as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_loop_var_def(
    mut op_array: *const zend_op_array,
    mut free_opline: *mut zend_op,
) -> *mut zend_op {
    let mut var: uint32_t = (*free_opline).op1.var;
    loop {
        free_opline = free_opline.offset(-1);
        if !(free_opline >= (*op_array).opcodes) {
            break;
        }
        if (*free_opline).result_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
            && (*free_opline).result.var == var
        {
            return free_opline as *mut zend_op;
        }
    }
    return ::core::ptr::null_mut::<zend_op>();
}
unsafe extern "C" fn zend_optimize(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    if (*op_array).type_0 as ::core::ffi::c_int == ZEND_EVAL_CODE {
        return;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_BEFORE_OPTIMIZER as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_LIVE_RANGES as uint32_t,
            b"before optimizer\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_void>(),
        );
    }
    if ZEND_OPTIMIZER_PASS_1 as zend_long & (*ctx).optimization_level != 0 {
        zend_optimizer_pass1(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_1 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 1\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_3 as zend_long & (*ctx).optimization_level != 0 {
        zend_optimizer_pass3(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_3 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 3\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_4 as zend_long & (*ctx).optimization_level != 0 {
        zend_optimize_func_calls(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_4 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 4\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_5 as zend_long & (*ctx).optimization_level != 0 {
        zend_optimize_cfg(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_5 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 5\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_6 as zend_long & (*ctx).optimization_level != 0
        && ZEND_OPTIMIZER_PASS_7 as zend_long & (*ctx).optimization_level == 0
    {
        zend_optimize_dfa(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_6 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 6\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_9 as zend_long & (*ctx).optimization_level != 0
        && ZEND_OPTIMIZER_PASS_7 as zend_long & (*ctx).optimization_level == 0
    {
        zend_optimize_temporary_variables(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_9 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 9\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if (ZEND_OPTIMIZER_PASS_10 | ZEND_OPTIMIZER_PASS_5) as zend_long & (*ctx).optimization_level
        == ZEND_OPTIMIZER_PASS_10 as zend_long
    {
        zend_optimizer_nop_removal(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_10 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 10\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_11 as zend_long & (*ctx).optimization_level != 0
        && (ZEND_OPTIMIZER_PASS_6 as zend_long & (*ctx).optimization_level == 0
            || ZEND_OPTIMIZER_PASS_7 as zend_long & (*ctx).optimization_level == 0)
    {
        zend_optimizer_compact_literals(op_array, ctx);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_11 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 11\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_13 as zend_long & (*ctx).optimization_level != 0
        && (ZEND_OPTIMIZER_PASS_6 as zend_long & (*ctx).optimization_level == 0
            || ZEND_OPTIMIZER_PASS_7 as zend_long & (*ctx).optimization_level == 0)
    {
        zend_optimizer_compact_vars(op_array);
        if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_13 as zend_long) {
            zend_dump_op_array(
                op_array,
                0 as uint32_t,
                b"after pass 13\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_void>(),
            );
        }
    }
    if ZEND_OPTIMIZER_PASS_7 as zend_long & (*ctx).optimization_level != 0 {
        return;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_OPTIMIZER as zend_long) {
        zend_dump_op_array(
            op_array,
            0 as uint32_t,
            b"after optimizer\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_void>(),
        );
    }
}
unsafe extern "C" fn zend_revert_pass_two(mut op_array: *mut zend_op_array) {
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    opline = (*op_array).opcodes as *mut zend_op;
    end = opline.offset((*op_array).last as isize);
    while opline < end {
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval)
                .offset_from((*op_array).literals)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op2.constant as int32_t as isize)
                as *mut zval)
                .offset_from((*op_array).literals)
                as ::core::ffi::c_long as uint32_t;
        }
        (*opline).result_type = ((*opline).result_type as ::core::ffi::c_int
            & (IS_TMP_VAR | IS_VAR | IS_CV | IS_CONST)) as uint8_t;
        opline = opline.offset(1);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut literals: *mut zval = (if 0 != 0 {
            if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*op_array).last_literal as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*op_array).last_literal as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*op_array).last_literal as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*op_array).last_literal as size_t),
            )
        }) as *mut zval;
        memcpy(
            literals as *mut ::core::ffi::c_void,
            (*op_array).literals as *const ::core::ffi::c_void,
            (::core::mem::size_of::<zval>() as size_t)
                .wrapping_mul((*op_array).last_literal as size_t),
        );
        (*op_array).literals = literals;
    }
    (*op_array).fn_flags &= !ZEND_ACC_DONE_PASS_TWO as uint32_t;
}
unsafe extern "C" fn zend_redo_pass_two(mut op_array: *mut zend_op_array) {
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if crate::zend_type_core::value_is_nonzero((*op_array).last_literal) {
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
    } else {
        if crate::zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
            _efree((*op_array).literals as *mut ::core::ffi::c_void);
        }
        (*op_array).literals = ::core::ptr::null_mut::<zval>();
    }
    opline = (*op_array).opcodes as *mut zend_op;
    end = opline.offset((*op_array).last as isize);
    while opline < end {
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((*op_array).literals.offset((*opline).op1.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((*op_array).literals.offset((*opline).op2.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_IS_IDENTICAL
            | ZEND_IS_NOT_IDENTICAL
            | ZEND_IS_EQUAL
            | ZEND_IS_NOT_EQUAL
            | ZEND_IS_SMALLER
            | ZEND_IS_SMALLER_OR_EQUAL
            | ZEND_CASE
            | ZEND_CASE_STRICT
            | ZEND_ISSET_ISEMPTY_CV
            | ZEND_ISSET_ISEMPTY_VAR
            | ZEND_ISSET_ISEMPTY_DIM_OBJ
            | ZEND_ISSET_ISEMPTY_PROP_OBJ
            | ZEND_ISSET_ISEMPTY_STATIC_PROP
            | ZEND_INSTANCEOF
            | ZEND_TYPE_CHECK
            | ZEND_DEFINED
            | ZEND_IN_ARRAY
            | ZEND_ARRAY_KEY_EXISTS => {
                if crate::zend_type_core::flags_any_set((*opline).result_type as ::core::ffi::c_int, IS_TMP_VAR) {
                    if opline.offset(1 as ::core::ffi::c_int as isize) < end {
                        if (*opline.offset(1 as ::core::ffi::c_int as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_JMPZ
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1_type
                                as ::core::ffi::c_int
                                == IS_TMP_VAR
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1.var
                                == (*opline).result.var
                        {
                            (*opline).result_type = (IS_SMART_BRANCH_JMPZ | IS_TMP_VAR) as uint8_t;
                        } else if (*opline.offset(1 as ::core::ffi::c_int as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_JMPNZ
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1_type
                                as ::core::ffi::c_int
                                == IS_TMP_VAR
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1.var
                                == (*opline).result.var
                        {
                            (*opline).result_type = (IS_SMART_BRANCH_JMPNZ | IS_TMP_VAR) as uint8_t;
                        }
                    }
                }
            }
            _ => {}
        }
        zend_vm_set_opcode_handler(opline);
        opline = opline.offset(1);
    }
    (*op_array).fn_flags |= ZEND_ACC_DONE_PASS_TWO as uint32_t;
}
unsafe extern "C" fn zend_redo_pass_two_ex(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
) {
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if crate::zend_type_core::value_is_nonzero((*op_array).last_literal) {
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
    } else {
        if crate::zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
            _efree((*op_array).literals as *mut ::core::ffi::c_void);
        }
        (*op_array).literals = ::core::ptr::null_mut::<zval>();
    }
    opline = (*op_array).opcodes as *mut zend_op;
    end = opline.offset((*op_array).last as isize);
    while opline < end {
        let mut ssa_op: *mut zend_ssa_op = (*ssa)
            .ops
            .offset(opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize)
            as *mut zend_ssa_op;
        let mut op1_info: uint32_t = if (*opline).op1_type as ::core::ffi::c_int == IS_UNUSED {
            0 as uint32_t
        } else {
            _ssa_op1_info(op_array, ssa, opline, ssa_op)
                & (MAY_BE_UNDEF
                    | MAY_BE_ANY
                    | MAY_BE_REF
                    | MAY_BE_ARRAY_OF_ANY
                    | MAY_BE_ARRAY_KEY_ANY) as uint32_t
        };
        let mut op2_info: uint32_t = if (*opline).op2_type as ::core::ffi::c_int == IS_UNUSED {
            0 as uint32_t
        } else {
            _ssa_op2_info(op_array, ssa, opline, ssa_op)
                & (MAY_BE_UNDEF
                    | MAY_BE_ANY
                    | MAY_BE_REF
                    | MAY_BE_ARRAY_OF_ANY
                    | MAY_BE_ARRAY_KEY_ANY) as uint32_t
        };
        let mut res_info: uint32_t = if (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_INC
            || (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_DEC
            || (*opline).opcode as ::core::ffi::c_int == ZEND_POST_INC
            || (*opline).opcode as ::core::ffi::c_int == ZEND_POST_DEC
        {
            if (*(*ssa)
                .ops
                .offset(opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize))
            .op1_def
                >= 0 as ::core::ffi::c_int
            {
                _ssa_op1_def_info(op_array, ssa, opline, ssa_op)
                    & (MAY_BE_UNDEF
                        | MAY_BE_ANY
                        | MAY_BE_REF
                        | MAY_BE_ARRAY_OF_ANY
                        | MAY_BE_ARRAY_KEY_ANY) as uint32_t
            } else {
                MAY_BE_ANY as uint32_t
            }
        } else if (*opline).result_type as ::core::ffi::c_int == IS_UNUSED {
            0 as uint32_t
        } else {
            _ssa_result_def_info(op_array, ssa, opline, ssa_op)
                & (MAY_BE_UNDEF
                    | MAY_BE_ANY
                    | MAY_BE_REF
                    | MAY_BE_ARRAY_OF_ANY
                    | MAY_BE_ARRAY_KEY_ANY) as uint32_t
        };
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((*op_array).literals.offset((*opline).op1.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((*op_array).literals.offset((*opline).op2.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_IS_IDENTICAL
            | ZEND_IS_NOT_IDENTICAL
            | ZEND_IS_EQUAL
            | ZEND_IS_NOT_EQUAL
            | ZEND_IS_SMALLER
            | ZEND_IS_SMALLER_OR_EQUAL
            | ZEND_CASE
            | ZEND_CASE_STRICT
            | ZEND_ISSET_ISEMPTY_CV
            | ZEND_ISSET_ISEMPTY_VAR
            | ZEND_ISSET_ISEMPTY_DIM_OBJ
            | ZEND_ISSET_ISEMPTY_PROP_OBJ
            | ZEND_ISSET_ISEMPTY_STATIC_PROP
            | ZEND_INSTANCEOF
            | ZEND_TYPE_CHECK
            | ZEND_DEFINED
            | ZEND_IN_ARRAY
            | ZEND_ARRAY_KEY_EXISTS => {
                if crate::zend_type_core::flags_any_set((*opline).result_type as ::core::ffi::c_int, IS_TMP_VAR) {
                    if opline.offset(1 as ::core::ffi::c_int as isize) < end {
                        if (*opline.offset(1 as ::core::ffi::c_int as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_JMPZ
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1_type
                                as ::core::ffi::c_int
                                == IS_TMP_VAR
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1.var
                                == (*opline).result.var
                        {
                            (*opline).result_type = (IS_SMART_BRANCH_JMPZ | IS_TMP_VAR) as uint8_t;
                        } else if (*opline.offset(1 as ::core::ffi::c_int as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_JMPNZ
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1_type
                                as ::core::ffi::c_int
                                == IS_TMP_VAR
                            && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1.var
                                == (*opline).result.var
                        {
                            (*opline).result_type = (IS_SMART_BRANCH_JMPNZ | IS_TMP_VAR) as uint8_t;
                        }
                    }
                }
            }
            _ => {}
        }
        zend_vm_set_opcode_handler_ex(opline, op1_info, op2_info, res_info);
        opline = opline.offset(1);
    }
    (*op_array).fn_flags |= ZEND_ACC_DONE_PASS_TWO as uint32_t;
}
unsafe extern "C" fn zend_optimize_op_array(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    zend_revert_pass_two(op_array);
    zend_optimize(op_array, ctx);
    zend_redo_pass_two(op_array);
    if crate::zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        zend_recalc_live_ranges(op_array, None);
    }
}
unsafe extern "C" fn zend_adjust_fcall_stack_size(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    opline = (*op_array).opcodes as *mut zend_op;
    end = opline.offset((*op_array).last as isize);
    while opline < end {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_INIT_FCALL {
            func = zend_hash_find_ptr(
                &raw mut (*(*ctx).script).function_table,
                (*((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize)
                    as *mut zval))
                    .value
                    .str_0 as *mut zend_string,
            ) as *mut zend_function;
            if crate::zend_type_core::ptr_is_present(func.is_null()) {
                (*opline).op1.num = zend_vm_calc_used_stack((*opline).extended_value, func);
            }
        }
        opline = opline.offset(1);
    }
}
unsafe extern "C" fn zend_adjust_fcall_stack_size_graph(mut op_array: *mut zend_op_array) {
    let mut func_info: *mut zend_func_info =
        (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
        let mut call_info: *mut zend_call_info = (*func_info).callee_info;
        while crate::zend_type_core::ptr_is_present(call_info.is_null()) {
            let mut opline: *mut zend_op = (*call_info).caller_init_opline;
            if crate::zend_type_core::ptr_is_present(opline.is_null())
                && crate::zend_type_core::ptr_is_present((*call_info).callee_func.is_null())
                && (*opline).opcode as ::core::ffi::c_int == ZEND_INIT_FCALL
            {
                (*opline).op1.num =
                    zend_vm_calc_used_stack((*opline).extended_value, (*call_info).callee_func);
            }
            call_info = (*call_info).next_callee;
        }
    }
}
unsafe extern "C" fn needs_live_range(
    mut op_array: *mut zend_op_array,
    mut def_opline: *mut zend_op,
) -> bool {
    let mut func_info: *mut zend_func_info =
        (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    let mut ssa_op: *mut zend_ssa_op = (*func_info)
        .ssa
        .ops
        .offset(def_opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize)
        as *mut zend_ssa_op;
    let mut ssa_var: ::core::ffi::c_int = (*ssa_op).result_def;
    if ssa_var < 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int != 0;
    }
    if !(*(*func_info).ssa.vars.offset(ssa_var as isize))
        .phi_use_chain
        .is_null()
    {
        ssa_var = (*(*(*func_info).ssa.vars.offset(ssa_var as isize)).phi_use_chain).ssa_var;
    }
    let mut type_0: uint32_t = (*(*func_info).ssa.var_info.offset(ssa_var as isize)).type_0;
    return type_0
        & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
            as uint32_t
        != 0 as uint32_t;
}
unsafe extern "C" fn zend_foreach_op_array_helper(
    mut op_array: *mut zend_op_array,
    mut func: zend_op_array_func_t,
    mut context: *mut ::core::ffi::c_void,
) {
    func.expect("non-null function pointer")(op_array, context);
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*op_array).num_dynamic_func_defs {
        zend_foreach_op_array_helper(
            *(*op_array).dynamic_func_defs.offset(i as isize),
            func,
            context,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_foreach_op_array(
    mut script: *mut zend_script,
    mut func: zend_op_array_func_t,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    zend_foreach_op_array_helper(&raw mut (*script).main_op_array, func, context);
    let mut __ht: *const HashTable = &raw mut (*script).function_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            op_array = (*_z).value.ptr as *mut zend_op_array;
            zend_foreach_op_array_helper(op_array, func, context);
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw mut (*script).class_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            zv = _z_0;
            if !(zval_get_type(zv) as ::core::ffi::c_int == IS_ALIAS_PTR) {
                let mut ce: *mut zend_class_entry = (*zv).value.ce as *mut zend_class_entry;
                let mut __ht_1: *const HashTable = &raw mut (*ce).function_table;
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
                        op_array = (*_z_1).value.ptr as *mut zend_op_array;
                        if (*op_array).scope == ce
                            && (*op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
                            && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
                            && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                        {
                            zend_foreach_op_array_helper(op_array, func, context);
                        }
                    }
                    _p_1 = _p_1.offset(1);
                }
                let mut property: *mut zend_property_info =
                    ::core::ptr::null_mut::<zend_property_info>();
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
                        property = (*_z_2).value.ptr as *mut zend_property_info;
                        let mut hooks: *mut *mut zend_function = (*property).hooks;
                        if (*property).ce == ce && crate::zend_type_core::ptr_is_present((*property).hooks.is_null()) {
                            let mut i: uint32_t = 0 as uint32_t;
                            while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                let mut hook: *mut zend_function = *hooks.offset(i as isize);
                                if crate::zend_type_core::ptr_is_present(hook.is_null())
                                    && (*hook).common.scope == ce
                                    && (**hooks.offset(i as isize)).op_array.fn_flags & ZEND_ACC_TRAIT_CLONE as uint32_t == 0
                                {
                                    zend_foreach_op_array_helper(
                                        &raw mut (**hooks.offset(i as isize)).op_array,
                                        func,
                                        context,
                                    );
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                    }
                    _p_2 = _p_2.offset(1);
                }
            }
        }
        _p_0 = _p_0.offset(1);
    }
}
unsafe extern "C" fn step_optimize_op_array(
    mut op_array: *mut zend_op_array,
    mut context: *mut ::core::ffi::c_void,
) {
    zend_optimize_op_array(op_array, context as *mut zend_optimizer_ctx);
}
unsafe extern "C" fn step_adjust_fcall_stack_size(
    mut op_array: *mut zend_op_array,
    mut context: *mut ::core::ffi::c_void,
) {
    zend_adjust_fcall_stack_size(op_array, context as *mut zend_optimizer_ctx);
}
unsafe extern "C" fn step_dump_after_optimizer(
    mut op_array: *mut zend_op_array,
    mut context: *mut ::core::ffi::c_void,
) {
    zend_dump_op_array(
        op_array,
        ZEND_DUMP_LIVE_RANGES as uint32_t,
        b"after optimizer\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_void>(),
    );
}
unsafe extern "C" fn zend_optimizer_call_registered_passes(
    mut script: *mut zend_script,
    mut ctx: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < zend_optimizer_registered_passes.last {
        if !zend_optimizer_registered_passes.pass[i as usize].is_none() {
            zend_optimizer_registered_passes.pass[i as usize].expect("non-null function pointer")(
                script, ctx,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimize_script(
    mut script: *mut zend_script,
    mut optimization_level: zend_long,
    mut debug_level: zend_long,
) {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ctx: zend_optimizer_ctx = _zend_optimizer_ctx {
        arena: ::core::ptr::null_mut::<zend_arena>(),
        script: ::core::ptr::null_mut::<zend_script>(),
        constants: ::core::ptr::null_mut::<HashTable>(),
        optimization_level: 0,
        debug_level: 0,
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    ctx.arena =
        zend_arena_create((64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t);
    ctx.script = script;
    ctx.constants = ::core::ptr::null_mut::<HashTable>();
    ctx.optimization_level = optimization_level;
    ctx.debug_level = debug_level;
    if ZEND_OPTIMIZER_PASS_6 as zend_long & optimization_level != 0
        && ZEND_OPTIMIZER_PASS_7 as zend_long & optimization_level != 0
    {
        let mut call_graph: zend_call_graph = _zend_call_graph {
            op_arrays_count: 0,
            op_arrays: ::core::ptr::null_mut::<*mut zend_op_array>(),
            func_infos: ::core::ptr::null_mut::<zend_func_info>(),
        };
        zend_build_call_graph(&raw mut ctx.arena, script, &raw mut call_graph);
        let mut i: ::core::ffi::c_int = 0;
        let mut func_info: *mut zend_func_info = ::core::ptr::null_mut::<zend_func_info>();
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            zend_revert_pass_two(*call_graph.op_arrays.offset(i as isize));
            zend_optimize(*call_graph.op_arrays.offset(i as isize), &raw mut ctx);
            i += 1;
        }
        zend_analyze_call_graph(&raw mut ctx.arena, script, &raw mut call_graph);
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            func_info = (**call_graph.op_arrays.offset(i as isize)).reserved
                [zend_func_info_rid as usize] as *mut zend_func_info;
            if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
                (*func_info).call_map = zend_build_call_map(
                    &raw mut ctx.arena,
                    func_info,
                    *call_graph.op_arrays.offset(i as isize),
                );
                if (**call_graph.op_arrays.offset(i as isize)).fn_flags & ZEND_ACC_HAS_RETURN_TYPE as uint32_t != 0
                {
                    zend_init_func_return_info(
                        *call_graph.op_arrays.offset(i as isize),
                        script,
                        &raw mut (*func_info).return_info,
                    );
                }
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            func_info = (**call_graph.op_arrays.offset(i as isize)).reserved
                [zend_func_info_rid as usize] as *mut zend_func_info;
            if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
                if zend_dfa_analyze_op_array(
                    *call_graph.op_arrays.offset(i as isize),
                    &raw mut ctx,
                    &raw mut (*func_info).ssa,
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    (*func_info).flags = (*func_info).ssa.cfg.flags;
                } else {
                    let mut pinfo: *mut *mut zend_func_info =
                        (&raw mut (**call_graph.op_arrays.offset(i as isize)).reserved
                            as *mut *mut ::core::ffi::c_void)
                            .offset(zend_func_info_rid as isize)
                            as *mut *mut ::core::ffi::c_void
                            as *mut *mut zend_func_info;
                    *pinfo = ::core::ptr::null_mut::<zend_func_info>();
                }
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            func_info = (**call_graph.op_arrays.offset(i as isize)).reserved
                [zend_func_info_rid as usize] as *mut zend_func_info;
            if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
                zend_dfa_optimize_op_array(
                    *call_graph.op_arrays.offset(i as isize),
                    &raw mut ctx,
                    &raw mut (*func_info).ssa,
                    (*func_info).call_map,
                );
            }
            i += 1;
        }
        if crate::zend_type_core::flags_any_set(debug_level, ZEND_DUMP_AFTER_PASS_7 as zend_long) {
            i = 0 as ::core::ffi::c_int;
            while i < call_graph.op_arrays_count {
                zend_dump_op_array(
                    *call_graph.op_arrays.offset(i as isize),
                    0 as uint32_t,
                    b"after pass 7\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_void>(),
                );
                i += 1;
            }
        }
        if ZEND_OPTIMIZER_PASS_9 as zend_long & optimization_level != 0 {
            i = 0 as ::core::ffi::c_int;
            while i < call_graph.op_arrays_count {
                zend_optimize_temporary_variables(
                    *call_graph.op_arrays.offset(i as isize),
                    &raw mut ctx,
                );
                if crate::zend_type_core::flags_any_set(debug_level, ZEND_DUMP_AFTER_PASS_9 as zend_long) {
                    zend_dump_op_array(
                        *call_graph.op_arrays.offset(i as isize),
                        0 as uint32_t,
                        b"after pass 9\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_void>(),
                    );
                }
                i += 1;
            }
        }
        if ZEND_OPTIMIZER_PASS_11 as zend_long & optimization_level != 0 {
            i = 0 as ::core::ffi::c_int;
            while i < call_graph.op_arrays_count {
                zend_optimizer_compact_literals(
                    *call_graph.op_arrays.offset(i as isize),
                    &raw mut ctx,
                );
                if crate::zend_type_core::flags_any_set(debug_level, ZEND_DUMP_AFTER_PASS_11 as zend_long) {
                    zend_dump_op_array(
                        *call_graph.op_arrays.offset(i as isize),
                        0 as uint32_t,
                        b"after pass 11\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_void>(),
                    );
                }
                i += 1;
            }
        }
        if ZEND_OPTIMIZER_PASS_13 as zend_long & optimization_level != 0 {
            i = 0 as ::core::ffi::c_int;
            while i < call_graph.op_arrays_count {
                zend_optimizer_compact_vars(*call_graph.op_arrays.offset(i as isize));
                if crate::zend_type_core::flags_any_set(debug_level, ZEND_DUMP_AFTER_PASS_13 as zend_long) {
                    zend_dump_op_array(
                        *call_graph.op_arrays.offset(i as isize),
                        0 as uint32_t,
                        b"after pass 13\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_void>(),
                    );
                }
                i += 1;
            }
        }
        if ZEND_OPTIMIZER_PASS_12 as zend_long & optimization_level != 0 {
            i = 0 as ::core::ffi::c_int;
            while i < call_graph.op_arrays_count {
                zend_adjust_fcall_stack_size_graph(*call_graph.op_arrays.offset(i as isize));
                i += 1;
            }
        }
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            op_array = *call_graph.op_arrays.offset(i as isize);
            func_info = (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
            if crate::zend_type_core::ptr_is_present(func_info.is_null()) && crate::zend_type_core::ptr_is_present((*func_info).ssa.var_info.is_null()) {
                zend_redo_pass_two_ex(op_array, &raw mut (*func_info).ssa);
                if crate::zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
                    zend_recalc_live_ranges(
                        op_array,
                        Some(
                            needs_live_range
                                as unsafe extern "C" fn(*mut zend_op_array, *mut zend_op) -> bool,
                        ),
                    );
                }
            } else {
                zend_redo_pass_two(op_array);
                if crate::zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
                    zend_recalc_live_ranges(op_array, None);
                }
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < call_graph.op_arrays_count {
            let mut pinfo_0: *mut *mut zend_func_info =
                (&raw mut (**call_graph.op_arrays.offset(i as isize)).reserved
                    as *mut *mut ::core::ffi::c_void)
                    .offset(zend_func_info_rid as isize)
                    as *mut *mut ::core::ffi::c_void as *mut *mut zend_func_info;
            *pinfo_0 = ::core::ptr::null_mut::<zend_func_info>();
            i += 1;
        }
    } else {
        zend_foreach_op_array(
            script,
            Some(
                step_optimize_op_array
                    as unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> (),
            ),
            &raw mut ctx as *mut ::core::ffi::c_void,
        );
        if ZEND_OPTIMIZER_PASS_12 as zend_long & optimization_level != 0 {
            zend_foreach_op_array(
                script,
                Some(
                    step_adjust_fcall_stack_size
                        as unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> (),
                ),
                &raw mut ctx as *mut ::core::ffi::c_void,
            );
        }
    }
    let mut __ht: *const HashTable = &raw mut (*script).class_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            zv = _z;
            if !(zval_get_type(zv) as ::core::ffi::c_int == IS_ALIAS_PTR) {
                let mut ce: *mut zend_class_entry = (*zv).value.ce as *mut zend_class_entry;
                let mut __ht_0: *const HashTable = &raw mut (*ce).function_table;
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
                        name = (*_p_0).key as *mut zend_string;
                        op_array = (*_z_0).value.ptr as *mut zend_op_array;
                        if (*op_array).scope != ce
                            && (*op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
                        {
                            let mut orig_op_array: *mut zend_op_array = zend_hash_find_ptr(
                                &raw mut (*(*op_array).scope).function_table,
                                name as *mut zend_string,
                            )
                                as *mut zend_op_array;
                            if orig_op_array != op_array {
                                let mut fn_flags: uint32_t = (*op_array).fn_flags;
                                let mut prototype: *mut zend_function = (*op_array).prototype;
                                let mut ht: *mut HashTable = (*op_array).static_variables;
                                *op_array = *orig_op_array;
                                (*op_array).fn_flags = fn_flags;
                                (*op_array).prototype = prototype;
                                (*op_array).static_variables = ht;
                            }
                        }
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
        }
        _p = _p.offset(1);
    }
    zend_optimizer_call_registered_passes(script, &raw mut ctx as *mut ::core::ffi::c_void);
    if crate::zend_type_core::flags_any_set(debug_level, ZEND_DUMP_AFTER_OPTIMIZER as zend_long)
        && ZEND_OPTIMIZER_PASS_7 as zend_long & optimization_level != 0
    {
        zend_foreach_op_array(
            script,
            Some(
                step_dump_after_optimizer
                    as unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> (),
            ),
            NULL_0,
        );
    }
    if crate::zend_type_core::ptr_is_present(ctx.constants.is_null()) {
        zend_hash_destroy(ctx.constants);
    }
    zend_arena_destroy(ctx.arena);
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_register_pass(
    mut pass: zend_optimizer_pass_t,
) -> ::core::ffi::c_int {
    if pass.is_none() {
        return -(1 as ::core::ffi::c_int);
    }
    if zend_optimizer_registered_passes.last == ZEND_OPTIMIZER_MAX_REGISTERED_PASSES {
        return -(1 as ::core::ffi::c_int);
    }
    let fresh0 = zend_optimizer_registered_passes.last;
    zend_optimizer_registered_passes.last = zend_optimizer_registered_passes.last + 1;
    zend_optimizer_registered_passes.pass[fresh0 as usize] = pass;
    return zend_optimizer_registered_passes.last;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_unregister_pass(mut idx: ::core::ffi::c_int) {
    zend_optimizer_registered_passes.pass[(idx - 1 as ::core::ffi::c_int) as usize] = None;
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_startup() -> zend_result {
    return zend_func_info_startup();
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_shutdown() -> zend_result {
    return zend_func_info_shutdown();
}
pub const ZEND_FUNC_INDIRECT_VAR_ACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FUNC_VARARG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_DUMP_LIVE_RANGES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _const_op_type(mut zv: *const zval) -> uint32_t {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
        return MAY_BE_RC1 as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return zend_array_type_info(zv);
    } else {
        let mut tmp: uint32_t =
            ((1 as ::core::ffi::c_int) << zval_get_type(zv) as ::core::ffi::c_int) as uint32_t;
        if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn get_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
) -> uint32_t {
    if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) && ssa_var_num >= 0 as ::core::ffi::c_int {
        return (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0;
    } else {
        return (MAY_BE_UNDEF | MAY_BE_RC1) as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_REF as uint32_t
            | MAY_BE_INDIRECT as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t
            | MAY_BE_ARRAY_OF_REF as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op1_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op1.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op1_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op2_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op2.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op2_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op1_def_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    return get_ssa_var_info(
        ssa,
        if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
            (*ssa_op).op1_def
        } else {
            -(1 as ::core::ffi::c_int)
        },
    );
}
#[inline(always)]
unsafe extern "C" fn _ssa_result_def_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    return get_ssa_var_info(
        ssa,
        if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
            (*ssa_op).result_def
        } else {
            -(1 as ::core::ffi::c_int)
        },
    );
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
pub const MAY_BE_ARRAY_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_OF_ANY: ::core::ffi::c_int = MAY_BE_ANY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_REF: ::core::ffi::c_int = MAY_BE_REF << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_NUMERIC_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_STRING_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_KEY_LONG: ::core::ffi::c_int =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_ARRAY_KEY_STRING: ::core::ffi::c_int = MAY_BE_ARRAY_STRING_HASH;
pub const MAY_BE_ARRAY_KEY_ANY: ::core::ffi::c_int =
    MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING | MAY_BE_ARRAY_EMPTY;
pub const MAY_BE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
