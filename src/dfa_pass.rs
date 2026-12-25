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

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_build_cfg(
        arena: *mut *mut zend_arena,
        op_array: *const zend_op_array,
        build_flags: uint32_t,
        cfg: *mut zend_cfg,
    );
    fn zend_cfg_build_predecessors(arena: *mut *mut zend_arena, cfg: *mut zend_cfg);
    fn zend_cfg_compute_dominators_tree(op_array: *const zend_op_array, cfg: *mut zend_cfg);
    fn zend_cfg_identify_loops(op_array: *const zend_op_array, cfg: *mut zend_cfg);
    fn zend_build_ssa(
        arena: *mut *mut zend_arena,
        script: *const zend_script,
        op_array: *const zend_op_array,
        build_flags: uint32_t,
        ssa: *mut zend_ssa,
    ) -> zend_result;
    fn zend_ssa_compute_use_def_chains(
        arena: *mut *mut zend_arena,
        op_array: *const zend_op_array,
        ssa: *mut zend_ssa,
    );
    fn zend_ssa_unlink_use_chain(
        ssa: *mut zend_ssa,
        op: ::core::ffi::c_int,
        var: ::core::ffi::c_int,
    );
    fn zend_ssa_replace_use_chain(
        ssa: *mut zend_ssa,
        op: ::core::ffi::c_int,
        new_op: ::core::ffi::c_int,
        var: ::core::ffi::c_int,
    );
    fn zend_ssa_remove_predecessor(
        ssa: *mut zend_ssa,
        from: ::core::ffi::c_int,
        to: ::core::ffi::c_int,
    );
    fn zend_ssa_remove_instr(ssa: *mut zend_ssa, opline: *mut zend_op, ssa_op: *mut zend_ssa_op);
    fn zend_ssa_remove_phi(ssa: *mut zend_ssa, phi: *mut zend_ssa_phi);
    fn zend_ssa_remove_uses_of_var(ssa: *mut zend_ssa, var_num: ::core::ffi::c_int);
    fn zend_ssa_remove_block(
        op_array: *mut zend_op_array,
        ssa: *mut zend_ssa,
        b: ::core::ffi::c_int,
    );
    fn zend_ssa_rename_var_uses(
        ssa: *mut zend_ssa,
        old_var: ::core::ffi::c_int,
        new_var: ::core::ffi::c_int,
        update_types: bool,
    );
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn zend_dump_op_array(
        op_array: *const zend_op_array,
        dump_flags: uint32_t,
        msg: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_void,
    );
    fn zend_dump_dominators(op_array: *const zend_op_array, cfg: *const zend_cfg);
    fn zend_dump_ssa_variables(
        op_array: *const zend_op_array,
        ssa: *const zend_ssa,
        dump_flags: uint32_t,
    );
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
    fn zend_ssa_find_false_dependencies(op_array: *const zend_op_array, ssa: *mut zend_ssa);
    fn zend_ssa_find_sccs(op_array: *const zend_op_array, ssa: *mut zend_ssa);
    fn zend_ssa_inference(
        raena: *mut *mut zend_arena,
        op_array: *const zend_op_array,
        script: *const zend_script,
        ssa: *mut zend_ssa,
        optimization_level: zend_long,
    ) -> zend_result;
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
    fn zend_optimizer_get_class_entry(
        script: *const zend_script,
        op_array: *const zend_op_array,
        lcname: *mut zend_string,
    ) -> *mut zend_class_entry;
    fn zend_optimizer_migrate_jump(
        op_array: *mut zend_op_array,
        new_opline: *mut zend_op,
        opline: *mut zend_op,
    );
    fn zend_optimizer_shift_jump(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        shiftlist: *mut uint32_t,
    );
    fn sccp_optimize_op_array(
        ctx: *mut zend_optimizer_ctx,
        op_array: *mut zend_op_array,
        ssa: *mut zend_ssa,
        call_map: *mut *mut zend_call_info,
    ) -> ::core::ffi::c_int;
    fn dce_optimize_op_array(
        op_array: *mut zend_op_array,
        optimizer_ctx: *mut zend_optimizer_ctx,
        ssa: *mut zend_ssa,
        reorder_dtor_effects: bool,
    ) -> ::core::ffi::c_int;
    fn zend_ssa_escape_analysis(
        script: *const zend_script,
        op_array: *mut zend_op_array,
        ssa: *mut zend_ssa,
    ) -> zend_result;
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
pub struct zend_type_list {
    pub num_types: uint32_t,
    pub types: [zend_type; 1],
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
pub type _zend_ssa_alias_kind = ::core::ffi::c_uint;
pub const HTTP_RESPONSE_HEADER_ALIAS: _zend_ssa_alias_kind = 2;
pub const SYMTABLE_ALIAS: _zend_ssa_alias_kind = 1;
pub const NO_ALIAS: _zend_ssa_alias_kind = 0;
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

// Hand-written bitfield accessor (round 10): alias is bits 2..=3
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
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

// Hand-written bitfield accessor (round 10): use_as_double is bit 3
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn use_as_double(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 3) & 1 != 0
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
pub type zend_func_info = _zend_func_info;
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
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LITERAL_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_KIND_MASK: ::core::ffi::c_uint =
    _ZEND_TYPE_LIST_BIT | _ZEND_TYPE_NAME_BIT | _ZEND_TYPE_LITERAL_NAME_BIT;
pub const _ZEND_TYPE_INTERSECTION_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 19 as ::core::ffi::c_int;
pub const _ZEND_TYPE_MAY_BE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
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
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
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
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SUB: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MUL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37 as ::core::ffi::c_int;
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_CHECK_VAR: ::core::ffi::c_int = 49 as ::core::ffi::c_int;
pub const ZEND_CAST: ::core::ffi::c_int = 51 as ::core::ffi::c_int;
pub const ZEND_BOOL: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_NEW: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_SEND_VAL_EX: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129 as ::core::ffi::c_int;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131 as ::core::ffi::c_int;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_YIELD: ::core::ffi::c_int = 160 as ::core::ffi::c_int;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188;
pub const ZEND_IN_ARRAY: ::core::ffi::c_int = 189 as ::core::ffi::c_int;
pub const ZEND_MATCH: ::core::ffi::c_int = 195;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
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
pub const ZEND_OPTIMIZER_PASS_8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_OPTIMIZER_PASS_14: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_DUMP_AFTER_PASS_8: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_8;
pub const ZEND_DUMP_AFTER_PASS_14: ::core::ffi::c_int = ZEND_OPTIMIZER_PASS_14;
pub const ZEND_DUMP_BEFORE_DFA_PASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_DUMP_AFTER_DFA_PASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_CFG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_DOMINATORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_LIVENESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_PHI: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_SSA: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_DUMP_DFA_SSA_VARS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_BB_FOLLOW: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_BB_UNREACHABLE_FREE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_SSA_DEBUG_LIVENESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_SSA_DEBUG_PHI_PLACEMENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_CFG_NO_ENTRY_PREDECESSORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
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
pub const ZEND_FUNC_INDIRECT_VAR_ACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_dfa_analyze_op_array(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
    mut ssa: *mut zend_ssa,
) -> zend_result {
    let mut build_flags: uint32_t = 0;
    if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
        return FAILURE;
    }
    memset(
        ssa as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_ssa>() as size_t,
    );
    zend_build_cfg(
        &raw mut (*ctx).arena,
        op_array,
        ZEND_CFG_NO_ENTRY_PREDECESSORS as uint32_t,
        &raw mut (*ssa).cfg,
    );
    if crate::zend_type_core::flags_any_set((*ssa).cfg.flags, ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t) {
        return FAILURE;
    }
    zend_cfg_build_predecessors(&raw mut (*ctx).arena, &raw mut (*ssa).cfg);
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_CFG as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_CFG as uint32_t,
            b"dfa cfg\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ssa).cfg as *const ::core::ffi::c_void,
        );
    }
    zend_cfg_compute_dominators_tree(op_array, &raw mut (*ssa).cfg);
    zend_cfg_identify_loops(op_array, &raw mut (*ssa).cfg);
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_DOMINATORS as zend_long) {
        zend_dump_dominators(op_array, &raw mut (*ssa).cfg);
    }
    build_flags = 0 as uint32_t;
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_LIVENESS as zend_long) {
        build_flags |= ZEND_SSA_DEBUG_LIVENESS as uint32_t;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_PHI as zend_long) {
        build_flags |= ZEND_SSA_DEBUG_PHI_PLACEMENT as uint32_t;
    }
    if zend_build_ssa(
        &raw mut (*ctx).arena,
        (*ctx).script,
        op_array,
        build_flags,
        ssa,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_SSA as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_SSA as uint32_t,
            b"dfa ssa\0" as *const u8 as *const ::core::ffi::c_char,
            ssa as *const ::core::ffi::c_void,
        );
    }
    zend_ssa_compute_use_def_chains(&raw mut (*ctx).arena, op_array, ssa);
    zend_ssa_find_false_dependencies(op_array, ssa);
    zend_ssa_find_sccs(op_array, ssa);
    if zend_ssa_inference(
        &raw mut (*ctx).arena,
        op_array,
        (*ctx).script,
        ssa,
        (*ctx).optimization_level,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if zend_ssa_escape_analysis((*ctx).script, op_array, ssa) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_DFA_SSA_VARS as zend_long) {
        zend_dump_ssa_variables(op_array, ssa, 0 as uint32_t);
    }
    return SUCCESS;
}
unsafe extern "C" fn zend_ssa_remove_nops(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut blocks: *mut zend_basic_block = (*ssa).cfg.blocks;
    let mut blocks_end: *mut zend_basic_block = blocks.offset((*ssa).cfg.blocks_count as isize);
    let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut func_info: *mut zend_func_info = ::core::ptr::null_mut::<zend_func_info>();
    let mut j: ::core::ffi::c_int = 0;
    let mut i: uint32_t = 0 as uint32_t;
    let mut target: uint32_t = 0 as uint32_t;
    let mut shiftlist: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut use_heap: bool = false;
    use_heap = ((::core::mem::size_of::<uint32_t>() as usize)
        .wrapping_mul((*op_array).last as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    shiftlist = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).last as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).last as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).last as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).last as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_mul((*op_array).last as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).last as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut uint32_t;
    memset(
        shiftlist as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<uint32_t>() as size_t).wrapping_mul((*op_array).last as size_t),
    );
    func_info = (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
        let mut call_info: *mut *mut zend_call_info = &raw mut (*func_info).callee_info;
        while crate::zend_type_core::ptr_is_present((*call_info).is_null()) {
            if (*(**call_info).caller_init_opline).opcode as ::core::ffi::c_int == ZEND_NOP {
                *call_info = (**call_info).next_callee;
            } else {
                call_info = &raw mut (**call_info).next_callee;
            }
        }
    }
    b = blocks;
    while b < blocks_end {
        if (*b).flags & (ZEND_BB_REACHABLE as uint32_t | ZEND_BB_UNREACHABLE_FREE as uint32_t) != 0
        {
            if crate::zend_type_core::value_is_nonzero((*b).len) {
                let mut new_start: uint32_t = 0;
                let mut old_end: uint32_t = 0;
                while i < (*b).start {
                    *shiftlist.offset(i as isize) = i.wrapping_sub(target);
                    i = i.wrapping_add(1);
                }
                if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_UNREACHABLE_FREE as uint32_t) {
                    (*b).len = 1 as uint32_t;
                }
                new_start = target;
                old_end = (*b).start.wrapping_add((*b).len);
                while i < old_end {
                    *shiftlist.offset(i as isize) = i.wrapping_sub(target);
                    if ((*(*op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
                        != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        if i != target {
                            *(*op_array).opcodes.offset(target as isize) =
                                *(*op_array).opcodes.offset(i as isize);
                            *(*ssa).ops.offset(target as isize) = *(*ssa).ops.offset(i as isize);
                            *(*ssa).cfg.map.offset(target as isize) =
                                b.offset_from(blocks) as ::core::ffi::c_long as uint32_t;
                        }
                        target = target.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                (*b).start = new_start;
                if target != old_end {
                    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
                    let mut new_opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
                    (*b).len = target.wrapping_sub((*b).start);
                    opline = (*op_array)
                        .opcodes
                        .offset(old_end as isize)
                        .offset(-(1 as ::core::ffi::c_int as isize))
                        as *mut zend_op;
                    if !((*opline).opcode as ::core::ffi::c_int == ZEND_NOP) {
                        new_opline = (*op_array)
                            .opcodes
                            .offset(target as isize)
                            .offset(-(1 as ::core::ffi::c_int as isize))
                            as *mut zend_op;
                        zend_optimizer_migrate_jump(
                            op_array,
                            new_opline as *mut zend_op,
                            opline as *mut zend_op,
                        );
                    }
                }
            } else {
                (*b).start = target;
            }
        } else {
            (*b).start = target;
            (*b).len = 0 as uint32_t;
        }
        b = b.offset(1);
    }
    if target != (*op_array).last {
        i = target;
        while i < (*op_array).last {
            (*(*op_array).opcodes.offset(i as isize)).opcode = ZEND_NOP as uint8_t;
            (*(*op_array).opcodes.offset(i as isize)).op1_type = IS_UNUSED as uint8_t;
            (*(*op_array).opcodes.offset(i as isize)).op1.num =
                -(1 as ::core::ffi::c_int) as uint32_t;
            (*(*op_array).opcodes.offset(i as isize)).op2_type = IS_UNUSED as uint8_t;
            (*(*op_array).opcodes.offset(i as isize)).op2.num =
                -(1 as ::core::ffi::c_int) as uint32_t;
            (*(*op_array).opcodes.offset(i as isize)).result_type = IS_UNUSED as uint8_t;
            (*(*op_array).opcodes.offset(i as isize)).result.num =
                -(1 as ::core::ffi::c_int) as uint32_t;
            i = i.wrapping_add(1);
        }
        j = 0 as ::core::ffi::c_int;
        while j < (*ssa).vars_count {
            if (*(*ssa).vars.offset(j as isize)).definition >= 0 as ::core::ffi::c_int {
                let ref mut fresh0 = (*(*ssa).vars.offset(j as isize)).definition;
                *fresh0 = (*fresh0 as uint32_t).wrapping_sub(
                    *shiftlist.offset((*(*ssa).vars.offset(j as isize)).definition as isize),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if (*(*ssa).vars.offset(j as isize)).use_chain >= 0 as ::core::ffi::c_int {
                let ref mut fresh1 = (*(*ssa).vars.offset(j as isize)).use_chain;
                *fresh1 = (*fresh1 as uint32_t).wrapping_sub(
                    *shiftlist.offset((*(*ssa).vars.offset(j as isize)).use_chain as isize),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            j += 1;
        }
        i = 0 as uint32_t;
        while i < (*op_array).last {
            if (*(*ssa).ops.offset(i as isize)).op1_use_chain >= 0 as ::core::ffi::c_int {
                let ref mut fresh2 = (*(*ssa).ops.offset(i as isize)).op1_use_chain;
                *fresh2 = (*fresh2 as uint32_t).wrapping_sub(
                    *shiftlist.offset((*(*ssa).ops.offset(i as isize)).op1_use_chain as isize),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if (*(*ssa).ops.offset(i as isize)).op2_use_chain >= 0 as ::core::ffi::c_int {
                let ref mut fresh3 = (*(*ssa).ops.offset(i as isize)).op2_use_chain;
                *fresh3 = (*fresh3 as uint32_t).wrapping_sub(
                    *shiftlist.offset((*(*ssa).ops.offset(i as isize)).op2_use_chain as isize),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if (*(*ssa).ops.offset(i as isize)).res_use_chain >= 0 as ::core::ffi::c_int {
                let ref mut fresh4 = (*(*ssa).ops.offset(i as isize)).res_use_chain;
                *fresh4 = (*fresh4 as uint32_t).wrapping_sub(
                    *shiftlist.offset((*(*ssa).ops.offset(i as isize)).res_use_chain as isize),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            i = i.wrapping_add(1);
        }
        b = blocks;
        while b < blocks_end {
            if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) && crate::zend_type_core::value_is_nonzero((*b).len) {
                let mut opline_0: *mut zend_op = (*op_array)
                    .opcodes
                    .offset((*b).start as isize)
                    .offset((*b).len as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize));
                zend_optimizer_shift_jump(op_array, opline_0 as *mut zend_op, shiftlist);
            }
            b = b.offset(1);
        }
        j = 0 as ::core::ffi::c_int;
        while j < (*op_array).last_try_catch {
            let ref mut fresh5 = (*(*op_array).try_catch_array.offset(j as isize)).try_op;
            *fresh5 = (*fresh5).wrapping_sub(
                *shiftlist
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize),
            );
            let ref mut fresh6 = (*(*op_array).try_catch_array.offset(j as isize)).catch_op;
            *fresh6 = (*fresh6).wrapping_sub(
                *shiftlist
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize),
            );
            if (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0 {
                let ref mut fresh7 = (*(*op_array).try_catch_array.offset(j as isize)).finally_op;
                *fresh7 =
                    (*fresh7).wrapping_sub(*shiftlist.offset(
                        (*(*op_array).try_catch_array.offset(j as isize)).finally_op as isize,
                    ));
                let ref mut fresh8 = (*(*op_array).try_catch_array.offset(j as isize)).finally_end;
                *fresh8 = (*fresh8).wrapping_sub(*shiftlist.offset(
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_end as isize,
                ));
            }
            j += 1;
        }
        if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
            let mut call_info_0: *mut zend_call_info = (*func_info).callee_info;
            while crate::zend_type_core::ptr_is_present(call_info_0.is_null()) {
                (*call_info_0).caller_init_opline = (*call_info_0).caller_init_opline.offset(
                    -(*shiftlist.offset(
                        (*call_info_0)
                            .caller_init_opline
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as isize),
                );
                if crate::zend_type_core::ptr_is_present((*call_info_0).caller_call_opline.is_null()) {
                    (*call_info_0).caller_call_opline = (*call_info_0).caller_call_opline.offset(
                        -(*shiftlist.offset(
                            (*call_info_0)
                                .caller_call_opline
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as isize),
                    );
                }
                call_info_0 = (*call_info_0).next_callee;
            }
        }
        (*op_array).last = target;
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(shiftlist as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn safe_instanceof(
    mut ce1: *const zend_class_entry,
    mut ce2: *const zend_class_entry,
) -> bool {
    if ce1 == ce2 {
        return 1 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::flags_are_clear((*ce1).ce_flags, ZEND_ACC_LINKED as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    return instanceof_function(ce1, ce2);
}
#[inline]
unsafe extern "C" fn can_elide_list_type(
    mut script: *const zend_script,
    mut op_array: *const zend_op_array,
    mut use_info: *const zend_ssa_var_info,
    type_0: zend_type,
) -> bool {
    let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut is_intersection: bool =
        type_0.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t;
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if type_0.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = type_0.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        if (*single_type).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            return can_elide_list_type(script, op_array, use_info, *single_type);
        }
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut lcname: *mut zend_string =
                zend_string_tolower((*single_type).ptr as *mut zend_string);
            let mut ce: *const zend_class_entry =
                zend_optimizer_get_class_entry(script, op_array, lcname);
            zend_string_release(lcname as *mut zend_string);
            let mut result: bool =
                crate::zend_type_core::ptr_is_present(ce.is_null()) && safe_instanceof((*use_info).ce, ce) as ::core::ffi::c_int != 0;
            if result as ::core::ffi::c_int == !is_intersection as ::core::ffi::c_int {
                return result;
            }
        }
        _cur = _cur.offset(1);
        if !(_cur < _end) {
            break;
        }
    }
    return is_intersection;
}
#[inline]
unsafe extern "C" fn can_elide_return_type_check(
    mut script: *const zend_script,
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut ssa_op: *mut zend_ssa_op,
) -> bool {
    let mut arg_info: *mut zend_arg_info = (*op_array)
        .arg_info
        .offset(-(1 as ::core::ffi::c_int) as isize)
        as *mut zend_arg_info;
    let mut use_info: *mut zend_ssa_var_info =
        (*ssa).var_info.offset((*ssa_op).op1_use as isize) as *mut zend_ssa_var_info;
    let mut use_type: uint32_t = (*use_info).type_0 & (MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t;
    if crate::zend_type_core::flags_any_set(use_type, MAY_BE_REF as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::flags_any_set(use_type, MAY_BE_UNDEF as uint32_t) {
        use_type &= !MAY_BE_UNDEF as uint32_t;
        use_type |= MAY_BE_NULL as uint32_t;
    }
    let mut disallowed_types: uint32_t =
        use_type & !((*arg_info).type_0.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t);
    if crate::zend_type_core::value_is_zero(disallowed_types) {
        return true_0 != 0;
    }
    if disallowed_types == MAY_BE_OBJECT as uint32_t
        && crate::zend_type_core::ptr_is_present((*use_info).ce.is_null())
        && (*arg_info).type_0.type_mask & _ZEND_TYPE_KIND_MASK as uint32_t != 0 as uint32_t
    {
        return can_elide_list_type(script, op_array, use_info, (*arg_info).type_0);
    }
    return false_0 != 0;
}
unsafe extern "C" fn opline_supports_assign_contraction(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut opline: *mut zend_op,
    mut src_var: ::core::ffi::c_int,
    mut cv_var: uint32_t,
) -> bool {
    if (*opline).opcode as ::core::ffi::c_int == ZEND_NEW {
        return 0 as ::core::ffi::c_int != 0;
    }
    's_51: {
        let mut current_block_11: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_FRAMELESS_ICALL_3 => {
                if (*opline.offset(1 as ::core::ffi::c_int as isize)).op1_type as ::core::ffi::c_int
                    == IS_CV
                    && (*opline.offset(1 as ::core::ffi::c_int as isize)).op1.var == cv_var
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
                current_block_11 = 2174550201510133540;
            }
            ZEND_FRAMELESS_ICALL_2 => {
                current_block_11 = 2174550201510133540;
            }
            ZEND_FRAMELESS_ICALL_1 => {
                current_block_11 = 2134452903982518599;
            }
            _ => {
                break 's_51;
            }
        }
        match current_block_11 {
            2174550201510133540 => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CV && (*opline).op2.var == cv_var
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _ => {}
        }
        if (*opline).op1_type as ::core::ffi::c_int == IS_CV && (*opline).op1.var == cv_var {
            return 0 as ::core::ffi::c_int != 0;
        }
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_DO_ICALL
        || (*opline).opcode as ::core::ffi::c_int == ZEND_DO_UCALL
        || (*opline).opcode as ::core::ffi::c_int == ZEND_DO_FCALL
        || (*opline).opcode as ::core::ffi::c_int == ZEND_DO_FCALL_BY_NAME
    {
        let mut type_0: uint32_t = (*(*ssa).var_info.offset(src_var as isize)).type_0;
        let mut simple: uint32_t =
            (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG | MAY_BE_DOUBLE) as uint32_t;
        return type_0 & MAY_BE_ANY as uint32_t & !simple == 0;
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_POST_INC
        || (*opline).opcode as ::core::ffi::c_int == ZEND_POST_DEC
    {
        return (*opline).op1_type as ::core::ffi::c_int != IS_CV || (*opline).op1.var != cv_var;
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_INIT_ARRAY {
        return ((*opline).op1_type as ::core::ffi::c_int != IS_CV || (*opline).op1.var != cv_var)
            && ((*opline).op2_type as ::core::ffi::c_int != IS_CV || (*opline).op2.var != cv_var);
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_CAST
        && ((*opline).extended_value == IS_ARRAY as uint32_t
            || (*opline).extended_value == IS_OBJECT as uint32_t)
    {
        return (*opline).op1_type as ::core::ffi::c_int != IS_CV || (*opline).op1.var != cv_var;
    }
    if ((*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_DIM
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ_OP
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_DIM_OP)
        && (*opline).op1_type as ::core::ffi::c_int == IS_CV
        && (*opline).op1.var == cv_var
        && zend_may_throw(
            opline,
            (*ssa)
                .ops
                .offset((*(*ssa).vars.offset(src_var as isize)).definition as isize)
                as *mut zend_ssa_op,
            op_array,
            ssa,
        ) as ::core::ffi::c_int
            != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn variable_defined_or_used_in_range(
    mut ssa: *mut zend_ssa,
    mut var: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> bool {
    while start < end {
        let mut ssa_op: *const zend_ssa_op = (*ssa).ops.offset(start as isize) as *mut zend_ssa_op;
        if (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
            && (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).var == var
            || (*ssa_op).op2_def >= 0 as ::core::ffi::c_int
                && (*(*ssa).vars.offset((*ssa_op).op2_def as isize)).var == var
            || (*ssa_op).result_def >= 0 as ::core::ffi::c_int
                && (*(*ssa).vars.offset((*ssa_op).result_def as isize)).var == var
            || (*ssa_op).op1_use >= 0 as ::core::ffi::c_int
                && (*(*ssa).vars.offset((*ssa_op).op1_use as isize)).var == var
            || (*ssa_op).op2_use >= 0 as ::core::ffi::c_int
                && (*(*ssa).vars.offset((*ssa_op).op2_use as isize)).var == var
            || (*ssa_op).result_use >= 0 as ::core::ffi::c_int
                && (*(*ssa).vars.offset((*ssa_op).result_use as isize)).var == var
        {
            return 1 as ::core::ffi::c_int != 0;
        }
        start += 1;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_dfa_optimize_calls(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
) -> ::core::ffi::c_int {
    let mut func_info: *mut zend_func_info =
        (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present((*func_info).callee_info.is_null()) {
        let mut call_info: *mut zend_call_info = (*func_info).callee_info;
        loop {
            let mut op: *mut zend_op = (*call_info).caller_init_opline;
            if ((*op).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_2
                || (*op).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_3
                    && (*op.offset(1 as ::core::ffi::c_int as isize)).op1_type
                        as ::core::ffi::c_int
                        == IS_CONST)
                && crate::zend_type_core::ptr_is_present((*call_info).callee_func.is_null())
                && ((*(*(*call_info).callee_func).common.function_name).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*(*call_info).callee_func).common.function_name).val
                            as *mut ::core::ffi::c_char,
                        (*(*(*call_info).callee_func).common.function_name).len,
                        b"in_array\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0)
            {
                let mut strict: bool = 0 as ::core::ffi::c_int != 0;
                let mut has_opdata: bool =
                    (*op).opcode as ::core::ffi::c_int == ZEND_FRAMELESS_ICALL_3;
                if has_opdata {
                    if zend_is_true((*op_array).literals.offset(
                        (*op.offset(1 as ::core::ffi::c_int as isize)).op1.constant as isize,
                    )) {
                        strict = 1 as ::core::ffi::c_int != 0;
                    }
                }
                if (*op).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type((*op_array).literals.offset((*op).op2.constant as isize))
                        as ::core::ffi::c_int
                        == IS_ARRAY
                {
                    let mut ok: bool = 1 as ::core::ffi::c_int != 0;
                    let mut src: *mut HashTable =
                        (*(*op_array).literals.offset((*op).op2.constant as isize))
                            .value
                            .arr as *mut HashTable;
                    let mut dst: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut tmp: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut idx: zend_ulong = 0;
                    tmp.u1.type_info = IS_TRUE as uint32_t;
                    dst = if 0 != 0 {
                        if zend_hash_num_elements(src) <= HT_MIN_SIZE as uint32_t {
                            _zend_new_array_0()
                        } else {
                            _zend_new_array(zend_hash_num_elements(src))
                        }
                    } else {
                        _zend_new_array(zend_hash_num_elements(src))
                    };
                    if strict {
                        let mut __ht: *const HashTable = src;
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
                            if !((zval_get_type(_z) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                val = _z;
                                if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                                    zend_hash_add(
                                        dst,
                                        (*val).value.str_0 as *mut zend_string,
                                        &raw mut tmp,
                                    );
                                } else if zval_get_type(val) as ::core::ffi::c_int == IS_LONG {
                                    zend_hash_index_add(
                                        dst,
                                        (*val).value.lval as zend_ulong,
                                        &raw mut tmp,
                                    );
                                } else {
                                    zend_array_destroy(dst);
                                    ok = 0 as ::core::ffi::c_int != 0;
                                    break;
                                }
                            }
                            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                                as *mut zval;
                            _count = _count.wrapping_sub(1);
                        }
                    } else {
                        let mut __ht_0: *const HashTable = src;
                        let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
                        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_add(
                                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
                        while crate::zend_type_core::value_is_positive(_count_0) {
                            if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                val = _z_0;
                                if zval_get_type(val) as ::core::ffi::c_int != IS_STRING
                                    || _zend_handle_numeric_str(
                                        &raw mut (*(*val).value.str_0).val
                                            as *mut ::core::ffi::c_char,
                                        (*(*val).value.str_0).len,
                                        &raw mut idx,
                                    ) as ::core::ffi::c_int
                                        != 0
                                {
                                    zend_array_destroy(dst);
                                    ok = 0 as ::core::ffi::c_int != 0;
                                    break;
                                } else {
                                    zend_hash_add(
                                        dst,
                                        (*val).value.str_0 as *mut zend_string,
                                        &raw mut tmp,
                                    );
                                }
                            }
                            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                                as *mut zval;
                            _count_0 = _count_0.wrapping_sub(1);
                        }
                    }
                    if ok {
                        let mut __arr: *mut zend_array = dst as *mut zend_array;
                        let mut __z: *mut zval = &raw mut tmp;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                        (*op).opcode = ZEND_IN_ARRAY as uint8_t;
                        (*op).extended_value = strict as uint32_t;
                        (*op).op2.constant =
                            zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                        if has_opdata {
                            (*op.offset(1 as ::core::ffi::c_int as isize)).opcode =
                                ZEND_NOP as uint8_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).op1_type =
                                IS_UNUSED as uint8_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).op1.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).op2_type =
                                IS_UNUSED as uint8_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).op2.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).result_type =
                                IS_UNUSED as uint8_t;
                            (*op.offset(1 as ::core::ffi::c_int as isize)).result.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            removed_ops += 1;
                        }
                    }
                }
            }
            call_info = (*call_info).next_callee;
            if crate::zend_type_core::ptr_is_absent(call_info.is_null()) {
                break;
            }
        }
    }
    return removed_ops;
}
#[inline(always)]
unsafe extern "C" fn take_successor_0(
    mut ssa: *mut zend_ssa,
    mut block_num: ::core::ffi::c_int,
    mut block: *mut zend_basic_block,
) {
    if (*block).successors_count == 2 as ::core::ffi::c_int {
        if *(*block).successors.offset(1 as ::core::ffi::c_int as isize)
            != *(*block).successors.offset(0 as ::core::ffi::c_int as isize)
        {
            zend_ssa_remove_predecessor(
                ssa,
                block_num,
                *(*block).successors.offset(1 as ::core::ffi::c_int as isize),
            );
        }
        (*block).successors_count = 1 as ::core::ffi::c_int;
    }
}
#[inline(always)]
unsafe extern "C" fn take_successor_1(
    mut ssa: *mut zend_ssa,
    mut block_num: ::core::ffi::c_int,
    mut block: *mut zend_basic_block,
) {
    if (*block).successors_count == 2 as ::core::ffi::c_int {
        if *(*block).successors.offset(1 as ::core::ffi::c_int as isize)
            != *(*block).successors.offset(0 as ::core::ffi::c_int as isize)
        {
            zend_ssa_remove_predecessor(
                ssa,
                block_num,
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
            );
            *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                *(*block).successors.offset(1 as ::core::ffi::c_int as isize);
        }
        (*block).successors_count = 1 as ::core::ffi::c_int;
    }
}
#[inline(always)]
unsafe extern "C" fn take_successor_ex(
    mut ssa: *mut zend_ssa,
    mut block_num: ::core::ffi::c_int,
    mut block: *mut zend_basic_block,
    mut target_block: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*block).successors_count {
        if *(*block).successors.offset(i as isize) != target_block {
            zend_ssa_remove_predecessor(ssa, block_num, *(*block).successors.offset(i as isize));
        }
        i += 1;
    }
    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = target_block;
    (*block).successors_count = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn compress_block(
    mut op_array: *mut zend_op_array,
    mut block: *mut zend_basic_block,
) {
    while crate::zend_type_core::value_is_positive((*block).len) {
        let mut opline: *mut zend_op = (*op_array).opcodes.offset(
            (*block)
                .start
                .wrapping_add((*block).len)
                .wrapping_sub(1 as uint32_t) as isize,
        ) as *mut zend_op;
        if !((*opline).opcode as ::core::ffi::c_int == ZEND_NOP) {
            break;
        }
        (*block).len = (*block).len.wrapping_sub(1);
    }
}
unsafe extern "C" fn replace_predecessor(
    mut ssa: *mut zend_ssa,
    mut block_id: ::core::ffi::c_int,
    mut old_pred: ::core::ffi::c_int,
    mut new_pred: ::core::ffi::c_int,
) {
    let mut block: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(block_id as isize) as *mut zend_basic_block;
    let mut predecessors: *mut ::core::ffi::c_int = (*ssa)
        .cfg
        .predecessors
        .offset((*block).predecessor_offset as isize)
        as *mut ::core::ffi::c_int;
    let mut phi: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut i: ::core::ffi::c_int = 0;
    let mut old_pred_idx: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut new_pred_idx: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < (*block).predecessors_count {
        if *predecessors.offset(i as isize) == old_pred {
            old_pred_idx = i;
        }
        if *predecessors.offset(i as isize) == new_pred {
            new_pred_idx = i;
        }
        i += 1;
    }
    if new_pred_idx == -(1 as ::core::ffi::c_int) {
        *predecessors.offset(old_pred_idx as isize) = new_pred;
    } else {
        memmove(
            predecessors.offset(old_pred_idx as isize) as *mut ::core::ffi::c_void,
            predecessors
                .offset(old_pred_idx as isize)
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                ((*block).predecessors_count - old_pred_idx - 1 as ::core::ffi::c_int) as size_t,
            ),
        );
        phi = (*(*ssa).blocks.offset(block_id as isize)).phis;
        while crate::zend_type_core::ptr_is_present(phi.is_null()) {
            if (*phi).pi >= 0 as ::core::ffi::c_int {
                if (*phi).pi == old_pred || (*phi).pi == new_pred {
                    zend_ssa_rename_var_uses(
                        ssa,
                        (*phi).ssa_var,
                        *(*phi).sources.offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int != 0,
                    );
                    zend_ssa_remove_phi(ssa, phi);
                }
            } else {
                memmove(
                    (*phi).sources.offset(old_pred_idx as isize) as *mut ::core::ffi::c_void,
                    (*phi)
                        .sources
                        .offset(old_pred_idx as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((*block).predecessors_count - old_pred_idx - 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
                );
            }
            phi = (*phi).next;
        }
        (*block).predecessors_count -= 1;
    };
}
unsafe extern "C" fn zend_ssa_replace_control_link(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
    mut new_to: ::core::ffi::c_int,
) {
    let mut src: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(from as isize) as *mut zend_basic_block;
    let mut old: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(to as isize) as *mut zend_basic_block;
    let mut dst: *mut zend_basic_block =
        (*ssa).cfg.blocks.offset(new_to as isize) as *mut zend_basic_block;
    let mut i: ::core::ffi::c_int = 0;
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    i = 0 as ::core::ffi::c_int;
    while i < (*src).successors_count {
        if *(*src).successors.offset(i as isize) == to {
            *(*src).successors.offset(i as isize) = new_to;
        }
        i += 1;
    }
    if crate::zend_type_core::value_is_positive((*src).len) {
        opline = (*op_array)
            .opcodes
            .offset((*src).start as isize)
            .offset((*src).len as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)) as *mut zend_op;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_JMP | ZEND_FAST_CALL => {
                (*opline).op1.jmp_offset = ((*op_array).opcodes.offset((*dst).start as isize)
                    as *mut ::core::ffi::c_char)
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
                if (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                    as *mut zend_op
                    == (*op_array).opcodes.offset((*old).start as isize)
                {
                    (*opline).op2.jmp_offset = ((*op_array).opcodes.offset((*dst).start as isize)
                        as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as uint32_t;
                }
            }
            ZEND_CATCH => {
                if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                    if (opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op
                        == (*op_array).opcodes.offset((*old).start as isize)
                    {
                        (*opline).op2.jmp_offset =
                            ((*op_array).opcodes.offset((*dst).start as isize)
                                as *mut ::core::ffi::c_char)
                                .offset_from(opline as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long as uint32_t;
                    }
                }
            }
            ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                if ((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    == (*old).start as ::core::ffi::c_long
                {
                    (*opline).extended_value =
                        ((*op_array).opcodes.offset((*dst).start as isize) as *mut zend_op
                            as *mut ::core::ffi::c_char)
                            .offset_from(opline as *mut ::core::ffi::c_char)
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        zv = _z;
                        if ((opline as *mut ::core::ffi::c_char)
                            .offset((*zv).value.lval as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long
                            == (*old).start as ::core::ffi::c_long
                        {
                            (*zv).value.lval = ((*op_array).opcodes.offset((*dst).start as isize)
                                as *mut zend_op
                                as *mut ::core::ffi::c_char)
                                .offset_from(opline as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as zend_long;
                        }
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
                if ((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    == (*old).start as ::core::ffi::c_long
                {
                    (*opline).extended_value =
                        ((*op_array).opcodes.offset((*dst).start as isize) as *mut zend_op
                            as *mut ::core::ffi::c_char)
                            .offset_from(opline as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long as uint32_t;
                }
            }
            _ => {}
        }
    }
    replace_predecessor(ssa, new_to, to, from);
}
unsafe extern "C" fn zend_ssa_unlink_block(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut block: *mut zend_basic_block,
    mut block_num: ::core::ffi::c_int,
) {
    if (*block).predecessors_count == 1 as ::core::ffi::c_int
        && (*(*ssa).blocks.offset(block_num as isize)).phis.is_null()
    {
        let mut predecessors: *mut ::core::ffi::c_int =
            ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut i: ::core::ffi::c_int = 0;
        let mut fe_fetch_block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
        predecessors = (*ssa)
            .cfg
            .predecessors
            .offset((*block).predecessor_offset as isize)
            as *mut ::core::ffi::c_int;
        if (*block).predecessors_count == 1 as ::core::ffi::c_int
            && crate::zend_type_core::flags_any_set((*block).flags, ZEND_BB_FOLLOW as uint32_t)
        {
            let mut pred_block: *mut zend_basic_block = (*ssa)
                .cfg
                .blocks
                .offset(*predecessors.offset(0 as ::core::ffi::c_int as isize) as isize)
                as *mut zend_basic_block;
            if crate::zend_type_core::value_is_positive((*pred_block).len)
                && crate::zend_type_core::flags_any_set((*pred_block).flags, ZEND_BB_REACHABLE as uint32_t)
            {
                if ((*(*op_array).opcodes.offset(
                    (*pred_block)
                        .start
                        .wrapping_add((*pred_block).len)
                        .wrapping_sub(1 as uint32_t) as isize,
                ))
                .opcode as ::core::ffi::c_int
                    == ZEND_FE_FETCH_R
                    || (*(*op_array).opcodes.offset(
                        (*pred_block)
                            .start
                            .wrapping_add((*pred_block).len)
                            .wrapping_sub(1 as uint32_t) as isize,
                    ))
                    .opcode as ::core::ffi::c_int
                        == ZEND_FE_FETCH_RW)
                    && (*(*op_array).opcodes.offset(
                        (*pred_block)
                            .start
                            .wrapping_add((*pred_block).len)
                            .wrapping_sub(1 as uint32_t) as isize,
                    ))
                    .op2_type as ::core::ffi::c_int
                        == IS_CV
                {
                    fe_fetch_block = pred_block;
                }
            }
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*block).predecessors_count {
            zend_ssa_replace_control_link(
                op_array,
                ssa,
                *predecessors.offset(i as isize),
                block_num,
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize),
            );
            i += 1;
        }
        zend_ssa_remove_block(op_array, ssa, block_num);
        if crate::zend_type_core::ptr_is_present(fe_fetch_block.is_null())
            && *(*fe_fetch_block)
                .successors
                .offset(0 as ::core::ffi::c_int as isize)
                == *(*fe_fetch_block)
                    .successors
                    .offset(1 as ::core::ffi::c_int as isize)
        {
            let mut ssa_var: ::core::ffi::c_int = (*(*ssa).ops.offset(
                (*fe_fetch_block)
                    .start
                    .wrapping_add((*fe_fetch_block).len)
                    .wrapping_sub(1 as uint32_t) as isize,
            ))
            .op2_def;
            if ssa_var >= 0 as ::core::ffi::c_int {
                zend_ssa_remove_uses_of_var(ssa, ssa_var);
            }
        }
    }
}
unsafe extern "C" fn zend_dfa_optimize_jmps(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut removed_ops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut block_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    block_num = 1 as ::core::ffi::c_int;
    while block_num < (*ssa).cfg.blocks_count {
        let mut block: *mut zend_basic_block =
            (*ssa).cfg.blocks.offset(block_num as isize) as *mut zend_basic_block;
        if !(crate::zend_type_core::flags_are_clear((*block).flags, ZEND_BB_REACHABLE as uint32_t)) {
            compress_block(op_array, block);
            if crate::zend_type_core::value_is_zero((*block).len) {
                zend_ssa_unlink_block(op_array, ssa, block, block_num);
            }
        }
        block_num += 1;
    }
    block_num = 0 as ::core::ffi::c_int;
    while block_num < (*ssa).cfg.blocks_count
        && (*(*ssa).cfg.blocks.offset(block_num as isize)).flags & ZEND_BB_REACHABLE as uint32_t
            == 0
    {
        block_num += 1;
    }
    while block_num < (*ssa).cfg.blocks_count {
        let mut next_block_num: ::core::ffi::c_int = block_num + 1 as ::core::ffi::c_int;
        let mut block_0: *mut zend_basic_block =
            (*ssa).cfg.blocks.offset(block_num as isize) as *mut zend_basic_block;
        let mut op_num: uint32_t = 0;
        let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut ssa_op: *mut zend_ssa_op = ::core::ptr::null_mut::<zend_ssa_op>();
        let mut can_follow: bool = 1 as ::core::ffi::c_int != 0;
        while next_block_num < (*ssa).cfg.blocks_count
            && (*(*ssa).cfg.blocks.offset(next_block_num as isize)).flags
                & ZEND_BB_REACHABLE as uint32_t
                == 0
        {
            if (*(*ssa).cfg.blocks.offset(next_block_num as isize)).flags
                & ZEND_BB_UNREACHABLE_FREE as uint32_t
                != 0
            {
                can_follow = 0 as ::core::ffi::c_int != 0;
            }
            next_block_num += 1;
        }
        if crate::zend_type_core::value_is_nonzero((*block_0).len) {
            op_num = (*block_0)
                .start
                .wrapping_add((*block_0).len)
                .wrapping_sub(1 as uint32_t);
            opline = (*op_array).opcodes.offset(op_num as isize) as *mut zend_op;
            ssa_op = (*ssa).ops.offset(op_num as isize);
            match (*opline).opcode as ::core::ffi::c_int {
                ZEND_JMP => {
                    current_block = 17610617752223565351;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMPZ => {
                    current_block = 12303679508349249163;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMPNZ => {
                    current_block = 18357355311784833053;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMPZ_EX => {
                    current_block = 4428470769666670959;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMPNZ_EX => {
                    current_block = 961046619460833930;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMP_SET => {
                    current_block = 3281340182028130310;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_COALESCE => {
                    current_block = 9255187738567101705;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_JMP_NULL => {
                    current_block = 6644752249785531703;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                    current_block = 15192110594423975189;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                ZEND_NOP => {
                    current_block = 15556128232964913185;
                    match current_block {
                        15192110594423975189 => {
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                let mut zv: *mut zval =
                                    (*op_array).literals.offset((*opline).op1.constant as isize);
                                let mut type_0: uint8_t = zval_get_type(zv);
                                let mut correct_type: bool = (*opline).opcode as ::core::ffi::c_int
                                    == ZEND_SWITCH_LONG
                                    && type_0 as ::core::ffi::c_int == IS_LONG
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                                        && type_0 as ::core::ffi::c_int == IS_STRING
                                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
                                        && (type_0 as ::core::ffi::c_int == IS_LONG
                                            || type_0 as ::core::ffi::c_int == IS_STRING);
                                if !correct_type
                                    && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                                {
                                    removed_ops += 1;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*block_0).successors.offset(
                                            ((*block_0).successors_count - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ),
                                    );
                                    current_block = 15556128232964913185;
                                } else {
                                    let mut target: uint32_t = 0;
                                    if correct_type {
                                        let mut jmptable: *mut HashTable = (*(*op_array)
                                            .literals
                                            .offset((*opline).op2.constant as isize))
                                        .value
                                        .arr
                                            as *mut HashTable;
                                        let mut jmp_zv: *mut zval =
                                            if type_0 as ::core::ffi::c_int == IS_LONG {
                                                zend_hash_index_find(
                                                    jmptable,
                                                    (*zv).value.lval as zend_ulong,
                                                )
                                                    as *mut zval
                                            } else {
                                                zend_hash_find(
                                                    jmptable,
                                                    (*zv).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zval
                                            };
                                        if crate::zend_type_core::ptr_is_present(jmp_zv.is_null()) {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*jmp_zv).value.lval as ::core::ffi::c_int as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        } else {
                                            target = ((opline as *mut ::core::ffi::c_char).offset(
                                                (*opline).extended_value as ::core::ffi::c_int
                                                    as isize,
                                            )
                                                as *mut zend_op)
                                                .offset_from((*op_array).opcodes)
                                                as ::core::ffi::c_long
                                                as uint32_t;
                                        }
                                    } else {
                                        target = ((opline as *mut ::core::ffi::c_char).offset(
                                            (*opline).extended_value as ::core::ffi::c_int as isize,
                                        )
                                            as *mut zend_op)
                                            .offset_from((*op_array).opcodes)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    }
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).extended_value = 0 as uint32_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op1.jmp_offset =
                                        ((*op_array).opcodes.offset(target as isize)
                                            as *mut ::core::ffi::c_char)
                                            .offset_from(opline as *mut ::core::ffi::c_char)
                                            as ::core::ffi::c_long
                                            as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    take_successor_ex(
                                        ssa,
                                        block_num,
                                        block_0,
                                        *(*ssa).cfg.map.offset(target as isize)
                                            as ::core::ffi::c_int,
                                    );
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        6644752249785531703 => {
                            let mut var_0: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var_0).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var_0).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                } else {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        9255187738567101705 => {
                            let mut var: *mut zend_ssa_var =
                                (*ssa).vars.offset((*ssa_op).result_def as isize)
                                    as *mut zend_ssa_var;
                            if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                                && (*var).use_chain < 0 as ::core::ffi::c_int
                                && crate::zend_type_core::ptr_is_absent((*var).phi_use_chain.is_null())
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) as ::core::ffi::c_int
                                    == IS_NULL
                                {
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    current_block = 15556128232964913185;
                                } else {
                                    (*opline).opcode = ZEND_JMP as uint8_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    (*opline).op1_type = (*opline).op2_type;
                                    (*opline).op1 = (*opline).op2;
                                    take_successor_0(ssa, block_num, block_0);
                                    current_block = 17610617752223565351;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        3281340182028130310 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                if !zend_is_true(
                                    (*op_array).literals.offset((*opline).op1.constant as isize),
                                ) {
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    removed_ops += 1;
                                    take_successor_1(ssa, block_num, block_0);
                                    zend_ssa_remove_result_def(ssa, ssa_op);
                                    current_block = 15556128232964913185;
                                } else {
                                    current_block = 3334301343165654039;
                                }
                            } else {
                                current_block = 3334301343165654039;
                            }
                        }
                        961046619460833930 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPNZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 18357355311784833053;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if !zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        4428470769666670959 => {
                            if (*(*ssa).vars.offset((*ssa_op).result_def as isize)).use_chain
                                < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset((*ssa_op).result_def as isize))
                                    .phi_use_chain
                                    .is_null()
                            {
                                (*opline).opcode = ZEND_JMPZ as uint8_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                zend_ssa_remove_result_def(ssa, ssa_op);
                                current_block = 12303679508349249163;
                            } else {
                                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                    if zend_is_true(
                                        (*op_array)
                                            .literals
                                            .offset((*opline).op1.constant as isize),
                                    ) {
                                        (*opline).opcode = ZEND_BOOL as uint8_t;
                                        take_successor_1(ssa, block_num, block_0);
                                    }
                                }
                                current_block = 3334301343165654039;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3334301343165654039 => {}
                        _ => {
                            match current_block {
                                18357355311784833053 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        } else {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        }
                                    } else if (*block_0).successors_count == 2 as ::core::ffi::c_int
                                    {
                                        if *(*block_0)
                                            .successors
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            == next_block_num
                                            && can_follow as ::core::ffi::c_int != 0
                                        {
                                            take_successor_0(ssa, block_num, block_0);
                                            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                                && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & MAY_BE_UNDEF as uint32_t
                                                    != 0
                                            {
                                                (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            } else if (*opline).op1_type as ::core::ffi::c_int
                                                == IS_CV
                                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                    & (MAY_BE_STRING
                                                        | MAY_BE_ARRAY
                                                        | MAY_BE_OBJECT
                                                        | MAY_BE_RESOURCE
                                                        | MAY_BE_REF)
                                                        as uint32_t
                                                    == 0
                                            {
                                                zend_ssa_remove_instr(
                                                    ssa,
                                                    opline as *mut zend_op,
                                                    ssa_op,
                                                );
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                (*opline).opcode = ZEND_FREE as uint8_t;
                                                (*opline).op2.num = 0 as uint32_t;
                                                current_block = 3334301343165654039;
                                            }
                                        } else {
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                12303679508349249163 => {
                                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                                        if zend_is_true(
                                            (*op_array)
                                                .literals
                                                .offset((*opline).op1.constant as isize),
                                        ) {
                                            (*opline).opcode = ZEND_NOP as uint8_t;
                                            (*opline).op1_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).op2_type = IS_UNUSED as uint8_t;
                                            (*opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            removed_ops += 1;
                                            take_successor_1(ssa, block_num, block_0);
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_JMP as uint8_t;
                                            (*opline).op1_type = (*opline).op2_type;
                                            (*opline).op1 = (*opline).op2;
                                            take_successor_0(ssa, block_num, block_0);
                                            current_block = 17610617752223565351;
                                        }
                                    } else if *(*block_0)
                                        .successors
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        == next_block_num
                                        && can_follow as ::core::ffi::c_int != 0
                                    {
                                        take_successor_0(ssa, block_num, block_0);
                                        if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & MAY_BE_UNDEF as uint32_t
                                                != 0
                                        {
                                            (*opline).opcode = ZEND_CHECK_VAR as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        } else if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                                            || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                                & (MAY_BE_STRING
                                                    | MAY_BE_ARRAY
                                                    | MAY_BE_OBJECT
                                                    | MAY_BE_RESOURCE
                                                    | MAY_BE_REF)
                                                    as uint32_t
                                                == 0
                                        {
                                            zend_ssa_remove_instr(
                                                ssa,
                                                opline as *mut zend_op,
                                                ssa_op,
                                            );
                                            removed_ops += 1;
                                            current_block = 15556128232964913185;
                                        } else {
                                            (*opline).opcode = ZEND_FREE as uint8_t;
                                            (*opline).op2.num = 0 as uint32_t;
                                            current_block = 3334301343165654039;
                                        }
                                    } else {
                                        current_block = 3334301343165654039;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                3334301343165654039 => {}
                                _ => {
                                    match current_block {
                                        17610617752223565351 => {
                                            if *(*block_0)
                                                .successors
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                == next_block_num
                                                && can_follow as ::core::ffi::c_int != 0
                                            {
                                                (*opline).opcode = ZEND_NOP as uint8_t;
                                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                                (*opline).op1.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                                (*opline).op2.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                (*opline).result_type = IS_UNUSED as uint8_t;
                                                (*opline).result.num =
                                                    -(1 as ::core::ffi::c_int) as uint32_t;
                                                removed_ops += 1;
                                                current_block = 15556128232964913185;
                                            } else {
                                                current_block = 3334301343165654039;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        3334301343165654039 => {}
                                        _ => {
                                            compress_block(op_array, block_0);
                                            if crate::zend_type_core::value_is_zero((*block_0).len) {
                                                if block_num > 0 as ::core::ffi::c_int {
                                                    zend_ssa_unlink_block(
                                                        op_array, ssa, block_0, block_num,
                                                    );
                                                    loop {
                                                        block_num -= 1;
                                                        if !(block_num >= 0 as ::core::ffi::c_int
                                                            && (*(*ssa)
                                                                .cfg
                                                                .blocks
                                                                .offset(block_num as isize))
                                                            .flags
                                                                & ZEND_BB_REACHABLE as uint32_t
                                                                == 0)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    if block_num >= 0 as ::core::ffi::c_int {
                                                        continue;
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
                _ => {}
            }
        }
        block_num = next_block_num;
    }
    return removed_ops;
}
unsafe extern "C" fn zend_dfa_try_to_replace_result(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut def: ::core::ffi::c_int,
    mut cv_var: ::core::ffi::c_int,
) -> bool {
    let mut result_var: ::core::ffi::c_int = (*(*ssa).ops.offset(def as isize)).result_def;
    let mut cv: uint32_t =
        (((*(*ssa).vars.offset(cv_var as isize)).var + ZEND_CALL_FRAME_SLOT) as usize)
            .wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
    if result_var >= 0 as ::core::ffi::c_int
        && (*(*ssa).var_info.offset(cv_var as isize)).type_0 & MAY_BE_REF as uint32_t == 0
        && (*(*ssa).vars.offset(cv_var as isize)).alias() as ::core::ffi::c_int
            == NO_ALIAS as ::core::ffi::c_int
        && (*(*ssa).vars.offset(result_var as isize))
            .phi_use_chain
            .is_null()
        && (*(*ssa).vars.offset(result_var as isize))
            .sym_use_chain
            .is_null()
    {
        let mut use_0: ::core::ffi::c_int = (*(*ssa).vars.offset(result_var as isize)).use_chain;
        if use_0 >= 0 as ::core::ffi::c_int
            && zend_ssa_next_use((*ssa).ops, result_var, use_0) < 0 as ::core::ffi::c_int
            && (*(*op_array).opcodes.offset(use_0 as isize)).opcode as ::core::ffi::c_int
                != ZEND_FREE
            && (*(*op_array).opcodes.offset(use_0 as isize)).opcode as ::core::ffi::c_int
                != ZEND_SEND_VAL
            && (*(*op_array).opcodes.offset(use_0 as isize)).opcode as ::core::ffi::c_int
                != ZEND_SEND_VAL_EX
            && (*(*op_array).opcodes.offset(use_0 as isize)).opcode as ::core::ffi::c_int
                != ZEND_VERIFY_RETURN_TYPE
            && (*(*op_array).opcodes.offset(use_0 as isize)).opcode as ::core::ffi::c_int
                != ZEND_YIELD
        {
            if use_0 > def {
                let mut i: ::core::ffi::c_int = use_0;
                let mut opline: *const zend_op =
                    (*op_array).opcodes.offset(use_0 as isize) as *mut zend_op;
                while i > def {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CV && (*opline).op1.var == cv
                        || (*opline).op2_type as ::core::ffi::c_int == IS_CV
                            && (*opline).op2.var == cv
                        || (*opline).result_type as ::core::ffi::c_int == IS_CV
                            && (*opline).result.var == cv
                    {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                    opline = opline.offset(-1);
                    i -= 1;
                }
                (*(*ssa).vars.offset(result_var as isize)).definition = -(1 as ::core::ffi::c_int);
                (*(*ssa).vars.offset(result_var as isize)).use_chain = -(1 as ::core::ffi::c_int);
                (*(*ssa).ops.offset(def as isize)).result_def = -(1 as ::core::ffi::c_int);
                (*(*op_array).opcodes.offset(def as isize)).result_type = IS_UNUSED as uint8_t;
                (*(*op_array).opcodes.offset(def as isize)).result.var = 0 as uint32_t;
                if (*(*ssa).ops.offset(use_0 as isize)).op1_use == result_var {
                    (*(*ssa).ops.offset(use_0 as isize)).op1_use = cv_var;
                    (*(*ssa).ops.offset(use_0 as isize)).op1_use_chain =
                        (*(*ssa).vars.offset(cv_var as isize)).use_chain;
                    (*(*ssa).vars.offset(cv_var as isize)).use_chain = use_0;
                    (*(*op_array).opcodes.offset(use_0 as isize)).op1_type = IS_CV as uint8_t;
                    (*(*op_array).opcodes.offset(use_0 as isize)).op1.var = cv;
                } else if (*(*ssa).ops.offset(use_0 as isize)).op2_use == result_var {
                    (*(*ssa).ops.offset(use_0 as isize)).op2_use = cv_var;
                    (*(*ssa).ops.offset(use_0 as isize)).op2_use_chain =
                        (*(*ssa).vars.offset(cv_var as isize)).use_chain;
                    (*(*ssa).vars.offset(cv_var as isize)).use_chain = use_0;
                    (*(*op_array).opcodes.offset(use_0 as isize)).op2_type = IS_CV as uint8_t;
                    (*(*op_array).opcodes.offset(use_0 as isize)).op2.var = cv;
                } else if (*(*ssa).ops.offset(use_0 as isize)).result_use == result_var {
                    (*(*ssa).ops.offset(use_0 as isize)).result_use = cv_var;
                    (*(*ssa).ops.offset(use_0 as isize)).res_use_chain =
                        (*(*ssa).vars.offset(cv_var as isize)).use_chain;
                    (*(*ssa).vars.offset(cv_var as isize)).use_chain = use_0;
                    (*(*op_array).opcodes.offset(use_0 as isize)).result_type = IS_CV as uint8_t;
                    (*(*op_array).opcodes.offset(use_0 as isize)).result.var = cv;
                }
                return 1 as ::core::ffi::c_int != 0;
            }
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_dfa_optimize_op_array(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
    mut ssa: *mut zend_ssa,
    mut call_map: *mut *mut zend_call_info,
) {
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_BEFORE_DFA_PASS as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_SSA as uint32_t,
            b"before dfa pass\0" as *const u8 as *const ::core::ffi::c_char,
            ssa as *const ::core::ffi::c_void,
        );
    }
    if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
        let mut op_1: ::core::ffi::c_int = 0;
        let mut v: ::core::ffi::c_int = 0;
        let mut remove_nops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut ssa_op: *mut zend_ssa_op = ::core::ptr::null_mut::<zend_ssa_op>();
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if ZEND_OPTIMIZER_PASS_8 as zend_long & (*ctx).optimization_level != 0 {
            if sccp_optimize_op_array(ctx, op_array, ssa, call_map) != 0 {
                remove_nops = 1 as ::core::ffi::c_int;
            }
            if zend_dfa_optimize_jmps(op_array, ssa) != 0 {
                remove_nops = 1 as ::core::ffi::c_int;
            }
            if !((*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info).is_null()
            {
                if zend_dfa_optimize_calls(op_array, ssa) != 0 {
                    remove_nops = 1 as ::core::ffi::c_int;
                }
            }
            if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_8 as zend_long) {
                zend_dump_op_array(
                    op_array,
                    ZEND_DUMP_SSA as uint32_t,
                    b"after sccp pass\0" as *const u8 as *const ::core::ffi::c_char,
                    ssa as *const ::core::ffi::c_void,
                );
            }
        }
        if ZEND_OPTIMIZER_PASS_14 as zend_long & (*ctx).optimization_level != 0 {
            if dce_optimize_op_array(op_array, ctx, ssa, 0 as ::core::ffi::c_int != 0) != 0 {
                remove_nops = 1 as ::core::ffi::c_int;
            }
            if zend_dfa_optimize_jmps(op_array, ssa) != 0 {
                remove_nops = 1 as ::core::ffi::c_int;
            }
            if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_PASS_14 as zend_long) {
                zend_dump_op_array(
                    op_array,
                    ZEND_DUMP_SSA as uint32_t,
                    b"after dce pass\0" as *const u8 as *const ::core::ffi::c_char,
                    ssa as *const ::core::ffi::c_void,
                );
            }
        }
        v = (*op_array).last_var;
        while v < (*ssa).vars_count {
            op_1 = (*(*ssa).vars.offset(v as isize)).definition;
            if !(op_1 < 0 as ::core::ffi::c_int) {
                opline = (*op_array).opcodes.offset(op_1 as isize) as *mut zend_op;
                ssa_op = (*ssa).ops.offset(op_1 as isize) as *mut zend_ssa_op;
                if (*(*ssa).var_info.offset(v as isize)).use_as_double() {
                    if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                        && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && !((*opline).result_type as ::core::ffi::c_int != IS_UNUSED)
                    {
                        let mut zv: *mut zval =
                            (*op_array).literals.offset((*opline).op2.constant as isize);
                        let mut __z: *mut zval = &raw mut tmp;
                        (*__z).value.dval = zval_get_double(zv);
                        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                        (*opline).op2.constant =
                            zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
                        && (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    {
                        let mut zv_0: *mut zval =
                            (*op_array).literals.offset((*opline).op1.constant as isize);
                        let mut __z_0: *mut zval = &raw mut tmp;
                        (*__z_0).value.dval = zval_get_double(zv_0);
                        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                        (*opline).op1.constant =
                            zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                    }
                } else if (*opline).opcode as ::core::ffi::c_int == ZEND_ADD
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_SUB
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_MUL
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_IS_EQUAL
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_IS_NOT_EQUAL
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_IS_SMALLER
                    || (*opline).opcode as ::core::ffi::c_int == ZEND_IS_SMALLER_OR_EQUAL
                {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                        && (*opline).op2_type as ::core::ffi::c_int != IS_CONST
                    {
                        let mut zv_1: *mut zval =
                            (*op_array).literals.offset((*opline).op1.constant as isize);
                        if _ssa_op2_info(op_array, ssa, opline, ssa_op) & MAY_BE_ANY as uint32_t
                            == MAY_BE_DOUBLE as uint32_t
                            && (*zv_1).u1.type_info == IS_LONG as uint32_t
                        {
                            let mut __z_1: *mut zval = &raw mut tmp;
                            (*__z_1).value.dval = zval_get_double(zv_1);
                            (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                            (*opline).op1.constant =
                                zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                            zv_1 = (*op_array).literals.offset((*opline).op1.constant as isize);
                        }
                        if (*opline).opcode as ::core::ffi::c_int == ZEND_ADD {
                            zv_1 = (*op_array).literals.offset((*opline).op1.constant as isize);
                            if _ssa_op2_info(op_array, ssa, opline, ssa_op)
                                & (MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t
                                == MAY_BE_LONG as uint32_t
                                && (*zv_1).u1.type_info == IS_LONG as uint32_t
                                && crate::zend_type_core::value_is_zero((*zv_1).value.lval)
                                || _ssa_op2_info(op_array, ssa, opline, ssa_op)
                                    & (MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t
                                    == MAY_BE_DOUBLE as uint32_t
                                    && (*zv_1).u1.type_info == IS_DOUBLE as uint32_t
                                    && (*zv_1).value.dval == 0.0f64
                            {
                                (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                                (*opline).op1_type = (*opline).op2_type;
                                (*opline).op1.var = (*opline).op2.var;
                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                (*opline).op2.num = 0 as uint32_t;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain;
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain =
                                    -(1 as ::core::ffi::c_int);
                            }
                        } else if (*opline).opcode as ::core::ffi::c_int == ZEND_MUL
                            && _ssa_op2_info(op_array, ssa, opline, ssa_op)
                                & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE))
                                    as uint32_t
                                == 0 as uint32_t
                        {
                            zv_1 = (*op_array).literals.offset((*opline).op1.constant as isize);
                            if (*zv_1).u1.type_info == IS_LONG as uint32_t
                                && (*zv_1).value.lval == 2 as zend_long
                                || (*zv_1).u1.type_info == IS_DOUBLE as uint32_t
                                    && (*zv_1).value.dval == 2.0f64
                                    && _ssa_op2_info(op_array, ssa, opline, ssa_op)
                                        & MAY_BE_LONG as uint32_t
                                        == 0
                            {
                                (*opline).opcode = ZEND_ADD as uint8_t;
                                (*opline).op1_type = (*opline).op2_type;
                                (*opline).op1.var = (*opline).op2.var;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain;
                            }
                        }
                    } else if (*opline).op1_type as ::core::ffi::c_int != IS_CONST
                        && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    {
                        let mut zv_2: *mut zval =
                            (*op_array).literals.offset((*opline).op2.constant as isize);
                        if _ssa_op1_info(op_array, ssa, opline, ssa_op) & MAY_BE_ANY as uint32_t
                            == MAY_BE_DOUBLE as uint32_t
                            && (*(*op_array).literals.offset((*opline).op2.constant as isize))
                                .u1
                                .type_info
                                == IS_LONG as uint32_t
                        {
                            let mut __z_2: *mut zval = &raw mut tmp;
                            (*__z_2).value.dval = zval_get_double(zv_2);
                            (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                            (*opline).op2.constant =
                                zend_optimizer_add_literal(op_array, &raw mut tmp) as uint32_t;
                            zv_2 = (*op_array).literals.offset((*opline).op2.constant as isize);
                        }
                        if (*opline).opcode as ::core::ffi::c_int == ZEND_ADD
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_SUB
                        {
                            if _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                & (MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t
                                == MAY_BE_LONG as uint32_t
                                && (*zv_2).u1.type_info == IS_LONG as uint32_t
                                && crate::zend_type_core::value_is_zero((*zv_2).value.lval)
                                || _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                    & (MAY_BE_ANY | MAY_BE_UNDEF) as uint32_t
                                    == MAY_BE_DOUBLE as uint32_t
                                    && (*zv_2).u1.type_info == IS_DOUBLE as uint32_t
                                    && (*zv_2).value.dval == 0.0f64
                            {
                                (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                (*opline).op2.num = 0 as uint32_t;
                            }
                        } else if (*opline).opcode as ::core::ffi::c_int == ZEND_MUL
                            && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE))
                                    as uint32_t
                                == 0 as uint32_t
                        {
                            zv_2 = (*op_array).literals.offset((*opline).op2.constant as isize);
                            if (*zv_2).u1.type_info == IS_LONG as uint32_t
                                && (*zv_2).value.lval == 2 as zend_long
                                || (*zv_2).u1.type_info == IS_DOUBLE as uint32_t
                                    && (*zv_2).value.dval == 2.0f64
                                    && _ssa_op1_info(op_array, ssa, opline, ssa_op)
                                        & MAY_BE_LONG as uint32_t
                                        == 0
                            {
                                (*opline).opcode = ZEND_ADD as uint8_t;
                                (*opline).op2_type = (*opline).op1_type;
                                (*opline).op2.var = (*opline).op1.var;
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use =
                                    (*(*ssa).ops.offset(op_1 as isize)).op1_use;
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain =
                                    (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain;
                            }
                        }
                    }
                } else if (*opline).opcode as ::core::ffi::c_int == ZEND_CONCAT {
                    if crate::zend_type_core::flags_are_clear(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_OBJECT as uint32_t)
                        && _ssa_op2_info(op_array, ssa, opline, ssa_op) & MAY_BE_OBJECT as uint32_t
                            == 0
                    {
                        (*opline).opcode = ZEND_FAST_CONCAT as uint8_t;
                    }
                } else if (*opline).opcode as ::core::ffi::c_int == ZEND_VERIFY_RETURN_TYPE
                    && (*opline).op1_type as ::core::ffi::c_int != IS_CONST
                    && (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                    && (*(*ssa).ops.offset(op_1 as isize)).op1_use >= 0 as ::core::ffi::c_int
                {
                    let mut orig_var: ::core::ffi::c_int =
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use;
                    let mut ret: ::core::ffi::c_int = (*(*ssa).vars.offset(v as isize)).use_chain;
                    if (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain
                        == -(1 as ::core::ffi::c_int)
                        && can_elide_return_type_check(
                            (*ctx).script,
                            op_array,
                            ssa,
                            (*ssa).ops.offset(op_1 as isize) as *mut zend_ssa_op,
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        zend_ssa_unlink_use_chain(ssa, op_1, orig_var);
                        if ret >= 0 as ::core::ffi::c_int {
                            (*(*ssa).ops.offset(ret as isize)).op1_use = orig_var;
                            (*(*ssa).ops.offset(ret as isize)).op1_use_chain =
                                (*(*ssa).vars.offset(orig_var as isize)).use_chain;
                            (*(*ssa).vars.offset(orig_var as isize)).use_chain = ret;
                        }
                        (*(*ssa).vars.offset(v as isize)).definition = -(1 as ::core::ffi::c_int);
                        (*(*ssa).vars.offset(v as isize)).use_chain = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_def = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use = -(1 as ::core::ffi::c_int);
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        remove_nops = 1 as ::core::ffi::c_int;
                    } else if ret >= 0 as ::core::ffi::c_int
                        && (*(*ssa).ops.offset(ret as isize)).op1_use == v
                        && (*(*ssa).ops.offset(ret as isize)).op1_use_chain
                            == -(1 as ::core::ffi::c_int)
                        && can_elide_return_type_check(
                            (*ctx).script,
                            op_array,
                            ssa,
                            (*ssa).ops.offset(op_1 as isize) as *mut zend_ssa_op,
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        zend_ssa_replace_use_chain(ssa, op_1, ret, orig_var);
                        (*(*ssa).ops.offset(ret as isize)).op1_use = orig_var;
                        (*(*ssa).ops.offset(ret as isize)).op1_use_chain =
                            (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain;
                        (*(*ssa).vars.offset(v as isize)).definition = -(1 as ::core::ffi::c_int);
                        (*(*ssa).vars.offset(v as isize)).use_chain = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_def = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use = -(1 as ::core::ffi::c_int);
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        remove_nops = 1 as ::core::ffi::c_int;
                    }
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
                    && (*(*ssa).ops.offset(op_1 as isize)).result_def == v
                    && (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
                    && (*(*ssa).var_info.offset(v as isize)).type_0
                        & (MAY_BE_STRING
                            | MAY_BE_ARRAY
                            | MAY_BE_OBJECT
                            | MAY_BE_RESOURCE
                            | MAY_BE_REF) as uint32_t
                        == 0
                {
                    let mut src_var: ::core::ffi::c_int =
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use;
                    if src_var >= 0 as ::core::ffi::c_int
                        && (*(*ssa).var_info.offset(src_var as isize)).type_0
                            & MAY_BE_REF as uint32_t
                            == 0
                        && (*(*ssa).var_info.offset(src_var as isize)).type_0
                            & (MAY_BE_UNDEF | MAY_BE_ANY) as uint32_t
                            != 0
                        && (*(*ssa).vars.offset(src_var as isize)).definition
                            >= 0 as ::core::ffi::c_int
                        && (*(*ssa)
                            .ops
                            .offset((*(*ssa).vars.offset(src_var as isize)).definition as isize))
                        .result_def
                            == src_var
                        && (*(*ssa)
                            .ops
                            .offset((*(*ssa).vars.offset(src_var as isize)).definition as isize))
                        .result_use
                            < 0 as ::core::ffi::c_int
                        && (*(*ssa).vars.offset(src_var as isize)).use_chain == op_1
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain
                            < 0 as ::core::ffi::c_int
                        && (*(*ssa).vars.offset(src_var as isize))
                            .phi_use_chain
                            .is_null()
                        && (*(*ssa).vars.offset(src_var as isize))
                            .sym_use_chain
                            .is_null()
                        && opline_supports_assign_contraction(
                            op_array,
                            ssa,
                            (*op_array)
                                .opcodes
                                .offset((*(*ssa).vars.offset(src_var as isize)).definition as isize)
                                as *mut zend_op,
                            src_var,
                            (*opline).result.var,
                        ) as ::core::ffi::c_int
                            != 0
                        && !variable_defined_or_used_in_range(
                            ssa,
                            ((*opline).result.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as ::core::ffi::c_int,
                            (*(*ssa).vars.offset(src_var as isize)).definition
                                + 1 as ::core::ffi::c_int,
                            op_1,
                        )
                    {
                        let mut orig_var_0: ::core::ffi::c_int =
                            (*(*ssa).ops.offset(op_1 as isize)).result_use;
                        let mut op_2: ::core::ffi::c_int =
                            (*(*ssa).vars.offset(src_var as isize)).definition;
                        if orig_var_0 >= 0 as ::core::ffi::c_int {
                            zend_ssa_unlink_use_chain(ssa, op_1, orig_var_0);
                        }
                        (*(*ssa).vars.offset(v as isize)).definition = op_2;
                        (*(*ssa).ops.offset(op_2 as isize)).result_def = v;
                        (*(*ssa).vars.offset(src_var as isize)).definition =
                            -(1 as ::core::ffi::c_int);
                        (*(*ssa).vars.offset(src_var as isize)).use_chain =
                            -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_def = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain =
                            -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).result_use = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).result_def = -(1 as ::core::ffi::c_int);
                        (*(*ssa).ops.offset(op_1 as isize)).res_use_chain =
                            -(1 as ::core::ffi::c_int);
                        (*(*op_array).opcodes.offset(op_2 as isize)).result_type =
                            (*opline).result_type;
                        (*(*op_array).opcodes.offset(op_2 as isize)).result.var =
                            (*opline).result.var;
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        remove_nops = 1 as ::core::ffi::c_int;
                        if (*(*op_array).opcodes.offset(op_2 as isize)).opcode as ::core::ffi::c_int
                            == ZEND_SUB
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op1_type
                                as ::core::ffi::c_int
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result_type
                                    as ::core::ffi::c_int
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op1.var
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result.var
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op2_type
                                as ::core::ffi::c_int
                                == IS_CONST
                            && zval_get_type((*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2.constant as isize,
                            )) as ::core::ffi::c_int
                                == IS_LONG
                            && (*(*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2.constant as isize,
                            ))
                            .value
                            .lval
                                == 1 as zend_long
                            && (*(*ssa).ops.offset(op_2 as isize)).op1_use
                                >= 0 as ::core::ffi::c_int
                            && (*(*ssa)
                                .var_info
                                .offset((*(*ssa).ops.offset(op_2 as isize)).op1_use as isize))
                            .type_0
                                & (MAY_BE_UNDEF
                                    | MAY_BE_NULL
                                    | MAY_BE_FALSE
                                    | MAY_BE_TRUE
                                    | MAY_BE_STRING
                                    | MAY_BE_ARRAY
                                    | MAY_BE_OBJECT
                                    | MAY_BE_RESOURCE
                                    | MAY_BE_REF) as uint32_t
                                == 0
                        {
                            (*(*op_array).opcodes.offset(op_2 as isize)).opcode =
                                ZEND_PRE_DEC as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*ssa).ops.offset(op_2 as isize)).result_def =
                                -(1 as ::core::ffi::c_int);
                            (*(*ssa).ops.offset(op_2 as isize)).op1_def = v;
                        } else if (*(*op_array).opcodes.offset(op_2 as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_ADD
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op1_type
                                as ::core::ffi::c_int
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result_type
                                    as ::core::ffi::c_int
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op1.var
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result.var
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op2_type
                                as ::core::ffi::c_int
                                == IS_CONST
                            && zval_get_type((*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2.constant as isize,
                            )) as ::core::ffi::c_int
                                == IS_LONG
                            && (*(*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2.constant as isize,
                            ))
                            .value
                            .lval
                                == 1 as zend_long
                            && (*(*ssa).ops.offset(op_2 as isize)).op1_use
                                >= 0 as ::core::ffi::c_int
                            && (*(*ssa)
                                .var_info
                                .offset((*(*ssa).ops.offset(op_2 as isize)).op1_use as isize))
                            .type_0
                                & (MAY_BE_FALSE
                                    | MAY_BE_TRUE
                                    | MAY_BE_STRING
                                    | MAY_BE_ARRAY
                                    | MAY_BE_OBJECT
                                    | MAY_BE_RESOURCE
                                    | MAY_BE_REF) as uint32_t
                                == 0
                        {
                            (*(*op_array).opcodes.offset(op_2 as isize)).opcode =
                                ZEND_PRE_INC as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*ssa).ops.offset(op_2 as isize)).result_def =
                                -(1 as ::core::ffi::c_int);
                            (*(*ssa).ops.offset(op_2 as isize)).op1_def = v;
                        } else if (*(*op_array).opcodes.offset(op_2 as isize)).opcode
                            as ::core::ffi::c_int
                            == ZEND_ADD
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op2_type
                                as ::core::ffi::c_int
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result_type
                                    as ::core::ffi::c_int
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op2.var
                                == (*(*op_array).opcodes.offset(op_2 as isize)).result.var
                            && (*(*op_array).opcodes.offset(op_2 as isize)).op1_type
                                as ::core::ffi::c_int
                                == IS_CONST
                            && zval_get_type((*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op1.constant as isize,
                            )) as ::core::ffi::c_int
                                == IS_LONG
                            && (*(*op_array).literals.offset(
                                (*(*op_array).opcodes.offset(op_2 as isize)).op1.constant as isize,
                            ))
                            .value
                            .lval
                                == 1 as zend_long
                            && (*(*ssa).ops.offset(op_2 as isize)).op2_use
                                >= 0 as ::core::ffi::c_int
                            && (*(*ssa)
                                .var_info
                                .offset((*(*ssa).ops.offset(op_2 as isize)).op2_use as isize))
                            .type_0
                                & (MAY_BE_FALSE
                                    | MAY_BE_TRUE
                                    | MAY_BE_STRING
                                    | MAY_BE_ARRAY
                                    | MAY_BE_OBJECT
                                    | MAY_BE_RESOURCE
                                    | MAY_BE_REF) as uint32_t
                                == 0
                        {
                            (*(*op_array).opcodes.offset(op_2 as isize)).opcode =
                                ZEND_PRE_INC as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op1_type =
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2_type;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op1.var =
                                (*(*op_array).opcodes.offset(op_2 as isize)).op2.var;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).op2.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result_type =
                                IS_UNUSED as uint8_t;
                            (*(*op_array).opcodes.offset(op_2 as isize)).result.num =
                                -(1 as ::core::ffi::c_int) as uint32_t;
                            (*(*ssa).ops.offset(op_2 as isize)).result_def =
                                -(1 as ::core::ffi::c_int);
                            (*(*ssa).ops.offset(op_2 as isize)).op1_def = v;
                            (*(*ssa).ops.offset(op_2 as isize)).op1_use =
                                (*(*ssa).ops.offset(op_2 as isize)).op2_use;
                            (*(*ssa).ops.offset(op_2 as isize)).op1_use_chain =
                                (*(*ssa).ops.offset(op_2 as isize)).op2_use_chain;
                            (*(*ssa).ops.offset(op_2 as isize)).op2_use =
                                -(1 as ::core::ffi::c_int);
                            (*(*ssa).ops.offset(op_2 as isize)).op2_use_chain =
                                -(1 as ::core::ffi::c_int);
                        }
                    }
                }
                if !((*(*ssa).vars.offset(v as isize)).var >= (*op_array).last_var) {
                    if (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && (*opline).result_type as ::core::ffi::c_int != IS_UNUSED
                    {
                        if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_INC
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_PRE_DEC
                        {
                            zend_dfa_try_to_replace_result(op_array, ssa, op_1, v);
                        } else if (*opline).opcode as ::core::ffi::c_int == ZEND_POST_INC {
                            let mut result_var: ::core::ffi::c_int =
                                (*(*ssa).ops.offset(op_1 as isize)).result_def;
                            if result_var >= 0 as ::core::ffi::c_int
                                && (*(*ssa).var_info.offset(result_var as isize)).type_0
                                    & ((MAY_BE_ANY | MAY_BE_REF | MAY_BE_UNDEF)
                                        - (MAY_BE_LONG | MAY_BE_DOUBLE))
                                        as uint32_t
                                    == 0 as uint32_t
                            {
                                let mut use_0: ::core::ffi::c_int =
                                    (*(*ssa).vars.offset(result_var as isize)).use_chain;
                                if use_0 >= 0 as ::core::ffi::c_int
                                    && (*(*op_array).opcodes.offset(use_0 as isize)).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_SMALLER
                                    && (*(*ssa).ops.offset(use_0 as isize)).op1_use == result_var
                                    && zend_dfa_try_to_replace_result(op_array, ssa, op_1, v)
                                        as ::core::ffi::c_int
                                        != 0
                                {
                                    (*opline).opcode = ZEND_PRE_INC as uint8_t;
                                    (*(*op_array).opcodes.offset(use_0 as isize)).opcode =
                                        ZEND_IS_SMALLER_OR_EQUAL as uint8_t;
                                }
                            }
                        } else if (*opline).opcode as ::core::ffi::c_int == ZEND_POST_DEC {
                            let mut result_var_0: ::core::ffi::c_int =
                                (*(*ssa).ops.offset(op_1 as isize)).result_def;
                            if result_var_0 >= 0 as ::core::ffi::c_int
                                && (*(*ssa).var_info.offset(result_var_0 as isize)).type_0
                                    & ((MAY_BE_ANY | MAY_BE_REF | MAY_BE_UNDEF)
                                        - (MAY_BE_LONG | MAY_BE_DOUBLE))
                                        as uint32_t
                                    == 0 as uint32_t
                            {
                                let mut use_1: ::core::ffi::c_int =
                                    (*(*ssa).vars.offset(result_var_0 as isize)).use_chain;
                                if use_1 >= 0 as ::core::ffi::c_int
                                    && (*(*op_array).opcodes.offset(use_1 as isize)).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_IS_SMALLER
                                    && (*(*ssa).ops.offset(use_1 as isize)).op2_use == result_var_0
                                    && zend_dfa_try_to_replace_result(op_array, ssa, op_1, v)
                                        as ::core::ffi::c_int
                                        != 0
                                {
                                    (*opline).opcode = ZEND_PRE_DEC as uint8_t;
                                    (*(*op_array).opcodes.offset(use_1 as isize)).opcode =
                                        ZEND_IS_SMALLER_OR_EQUAL as uint8_t;
                                }
                            }
                        }
                    }
                    if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && !((*opline).result_type as ::core::ffi::c_int != IS_UNUSED)
                    {
                        let mut orig_var_1: ::core::ffi::c_int =
                            (*(*ssa).ops.offset(op_1 as isize)).op1_use;
                        if orig_var_1 >= 0 as ::core::ffi::c_int
                            && (*(*ssa).var_info.offset(orig_var_1 as isize)).type_0
                                & (MAY_BE_STRING
                                    | MAY_BE_ARRAY
                                    | MAY_BE_OBJECT
                                    | MAY_BE_RESOURCE
                                    | MAY_BE_REF) as uint32_t
                                == 0
                        {
                            let mut src_var_0: ::core::ffi::c_int =
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use;
                            if (*opline).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
                                && src_var_0 >= 0 as ::core::ffi::c_int
                                && (*(*ssa).var_info.offset(src_var_0 as isize)).type_0
                                    & MAY_BE_REF as uint32_t
                                    == 0
                                && (*(*ssa).var_info.offset(src_var_0 as isize)).type_0
                                    & (MAY_BE_UNDEF | MAY_BE_ANY) as uint32_t
                                    != 0
                                && (*(*ssa).vars.offset(src_var_0 as isize)).definition
                                    >= 0 as ::core::ffi::c_int
                                && (*(*ssa).ops.offset(
                                    (*(*ssa).vars.offset(src_var_0 as isize)).definition as isize,
                                ))
                                .result_def
                                    == src_var_0
                                && (*(*ssa).ops.offset(
                                    (*(*ssa).vars.offset(src_var_0 as isize)).definition as isize,
                                ))
                                .result_use
                                    < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset(src_var_0 as isize)).use_chain == op_1
                                && (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain
                                    < 0 as ::core::ffi::c_int
                                && (*(*ssa).vars.offset(src_var_0 as isize))
                                    .phi_use_chain
                                    .is_null()
                                && (*(*ssa).vars.offset(src_var_0 as isize))
                                    .sym_use_chain
                                    .is_null()
                                && opline_supports_assign_contraction(
                                    op_array,
                                    ssa,
                                    (*op_array).opcodes.offset(
                                        (*(*ssa).vars.offset(src_var_0 as isize)).definition
                                            as isize,
                                    ) as *mut zend_op,
                                    src_var_0,
                                    (*opline).op1.var,
                                ) as ::core::ffi::c_int
                                    != 0
                                && !variable_defined_or_used_in_range(
                                    ssa,
                                    ((*opline).op1.var as usize)
                                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                        as uint32_t
                                        as ::core::ffi::c_int,
                                    (*(*ssa).vars.offset(src_var_0 as isize)).definition
                                        + 1 as ::core::ffi::c_int,
                                    op_1,
                                )
                            {
                                let mut op_2_0: ::core::ffi::c_int =
                                    (*(*ssa).vars.offset(src_var_0 as isize)).definition;
                                zend_ssa_unlink_use_chain(ssa, op_1, orig_var_1);
                                (*(*ssa).vars.offset(v as isize)).definition = op_2_0;
                                (*(*ssa).ops.offset(op_2_0 as isize)).result_def = v;
                                (*(*ssa).vars.offset(src_var_0 as isize)).definition =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).vars.offset(src_var_0 as isize)).use_chain =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op1_def =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain =
                                    -(1 as ::core::ffi::c_int);
                                (*(*op_array).opcodes.offset(op_2_0 as isize)).result_type =
                                    (*opline).op1_type;
                                (*(*op_array).opcodes.offset(op_2_0 as isize)).result.var =
                                    (*opline).op1.var;
                                (*opline).opcode = ZEND_NOP as uint8_t;
                                (*opline).op1_type = IS_UNUSED as uint8_t;
                                (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                (*opline).result_type = IS_UNUSED as uint8_t;
                                (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                remove_nops = 1 as ::core::ffi::c_int;
                                if (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode
                                    as ::core::ffi::c_int
                                    == ZEND_SUB
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op1_type
                                        as ::core::ffi::c_int
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize))
                                            .result_type
                                            as ::core::ffi::c_int
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op1.var
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize)).result.var
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                    && zval_get_type((*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.constant
                                            as isize,
                                    )) as ::core::ffi::c_int
                                        == IS_LONG
                                    && (*(*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.constant
                                            as isize,
                                    ))
                                    .value
                                    .lval
                                        == 1 as zend_long
                                    && (*(*ssa).ops.offset(op_2_0 as isize)).op1_use
                                        >= 0 as ::core::ffi::c_int
                                    && (*(*ssa).var_info.offset(
                                        (*(*ssa).ops.offset(op_2_0 as isize)).op1_use as isize,
                                    ))
                                    .type_0
                                        & (MAY_BE_UNDEF
                                            | MAY_BE_NULL
                                            | MAY_BE_FALSE
                                            | MAY_BE_TRUE
                                            | MAY_BE_STRING
                                            | MAY_BE_ARRAY
                                            | MAY_BE_OBJECT
                                            | MAY_BE_RESOURCE
                                            | MAY_BE_REF)
                                            as uint32_t
                                        == 0
                                {
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode =
                                        ZEND_PRE_DEC as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).result_def =
                                        -(1 as ::core::ffi::c_int);
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op1_def = v;
                                } else if (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode
                                    as ::core::ffi::c_int
                                    == ZEND_ADD
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op1_type
                                        as ::core::ffi::c_int
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize))
                                            .result_type
                                            as ::core::ffi::c_int
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op1.var
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize)).result.var
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                    && zval_get_type((*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.constant
                                            as isize,
                                    )) as ::core::ffi::c_int
                                        == IS_LONG
                                    && (*(*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.constant
                                            as isize,
                                    ))
                                    .value
                                    .lval
                                        == 1 as zend_long
                                    && (*(*ssa).ops.offset(op_2_0 as isize)).op1_use
                                        >= 0 as ::core::ffi::c_int
                                    && (*(*ssa).var_info.offset(
                                        (*(*ssa).ops.offset(op_2_0 as isize)).op1_use as isize,
                                    ))
                                    .type_0
                                        & (MAY_BE_FALSE
                                            | MAY_BE_TRUE
                                            | MAY_BE_STRING
                                            | MAY_BE_ARRAY
                                            | MAY_BE_OBJECT
                                            | MAY_BE_RESOURCE
                                            | MAY_BE_REF)
                                            as uint32_t
                                        == 0
                                {
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode =
                                        ZEND_PRE_INC as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).result_def =
                                        -(1 as ::core::ffi::c_int);
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op1_def = v;
                                } else if (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode
                                    as ::core::ffi::c_int
                                    == ZEND_ADD
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type
                                        as ::core::ffi::c_int
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize))
                                            .result_type
                                            as ::core::ffi::c_int
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.var
                                        == (*(*op_array).opcodes.offset(op_2_0 as isize)).result.var
                                    && (*(*op_array).opcodes.offset(op_2_0 as isize)).op1_type
                                        as ::core::ffi::c_int
                                        == IS_CONST
                                    && zval_get_type((*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op1.constant
                                            as isize,
                                    )) as ::core::ffi::c_int
                                        == IS_LONG
                                    && (*(*op_array).literals.offset(
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op1.constant
                                            as isize,
                                    ))
                                    .value
                                    .lval
                                        == 1 as zend_long
                                    && (*(*ssa).ops.offset(op_2_0 as isize)).op2_use
                                        >= 0 as ::core::ffi::c_int
                                    && (*(*ssa).var_info.offset(
                                        (*(*ssa).ops.offset(op_2_0 as isize)).op2_use as isize,
                                    ))
                                    .type_0
                                        & (MAY_BE_FALSE
                                            | MAY_BE_TRUE
                                            | MAY_BE_STRING
                                            | MAY_BE_ARRAY
                                            | MAY_BE_OBJECT
                                            | MAY_BE_RESOURCE
                                            | MAY_BE_REF)
                                            as uint32_t
                                        == 0
                                {
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).opcode =
                                        ZEND_PRE_INC as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op1_type =
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op1.var =
                                        (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.var;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).op2.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result_type =
                                        IS_UNUSED as uint8_t;
                                    (*(*op_array).opcodes.offset(op_2_0 as isize)).result.num =
                                        -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).result_def =
                                        -(1 as ::core::ffi::c_int);
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op1_def = v;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op1_use =
                                        (*(*ssa).ops.offset(op_2_0 as isize)).op2_use;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op1_use_chain =
                                        (*(*ssa).ops.offset(op_2_0 as isize)).op2_use_chain;
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op2_use =
                                        -(1 as ::core::ffi::c_int);
                                    (*(*ssa).ops.offset(op_2_0 as isize)).op2_use_chain =
                                        -(1 as ::core::ffi::c_int);
                                }
                            } else if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                                || (*opline).op2_type as ::core::ffi::c_int
                                    & (IS_TMP_VAR | IS_VAR | IS_CV)
                                    != 0
                                    && (*(*ssa).ops.offset(op_1 as isize)).op2_use
                                        >= 0 as ::core::ffi::c_int
                                    && (*(*ssa).ops.offset(op_1 as isize)).op2_def
                                        < 0 as ::core::ffi::c_int
                            {
                                if (*(*ssa).ops.offset(op_1 as isize)).op1_use
                                    != (*(*ssa).ops.offset(op_1 as isize)).op2_use
                                {
                                    zend_ssa_unlink_use_chain(ssa, op_1, orig_var_1);
                                } else {
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain =
                                        (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain;
                                }
                                (*(*ssa).ops.offset(op_1 as isize)).result_def = v;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_def =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use;
                                (*(*ssa).ops.offset(op_1 as isize)).op1_use_chain =
                                    (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain;
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use =
                                    -(1 as ::core::ffi::c_int);
                                (*(*ssa).ops.offset(op_1 as isize)).op2_use_chain =
                                    -(1 as ::core::ffi::c_int);
                                (*opline).result_type = (*opline).op1_type;
                                (*opline).result.var = (*opline).op1.var;
                                (*opline).op1_type = (*opline).op2_type;
                                (*opline).op1.var = (*opline).op2.var;
                                (*opline).op2_type = IS_UNUSED as uint8_t;
                                (*opline).op2.var = 0 as uint32_t;
                                (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                            }
                        }
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP
                        && (*opline).extended_value == ZEND_ADD as uint32_t
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize),
                        ) as ::core::ffi::c_int
                            == IS_LONG
                        && (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .lval
                            == 1 as zend_long
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_use >= 0 as ::core::ffi::c_int
                        && (*(*ssa)
                            .var_info
                            .offset((*(*ssa).ops.offset(op_1 as isize)).op1_use as isize))
                        .type_0
                            & (MAY_BE_FALSE
                                | MAY_BE_TRUE
                                | MAY_BE_STRING
                                | MAY_BE_ARRAY
                                | MAY_BE_OBJECT
                                | MAY_BE_RESOURCE
                                | MAY_BE_REF) as uint32_t
                            == 0
                    {
                        (*opline).opcode = ZEND_PRE_INC as uint8_t;
                        (*opline).extended_value = 0 as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP
                        && (*opline).extended_value == ZEND_SUB as uint32_t
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize),
                        ) as ::core::ffi::c_int
                            == IS_LONG
                        && (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .lval
                            == 1 as zend_long
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_use >= 0 as ::core::ffi::c_int
                        && (*(*ssa)
                            .var_info
                            .offset((*(*ssa).ops.offset(op_1 as isize)).op1_use as isize))
                        .type_0
                            & (MAY_BE_UNDEF
                                | MAY_BE_NULL
                                | MAY_BE_FALSE
                                | MAY_BE_TRUE
                                | MAY_BE_STRING
                                | MAY_BE_ARRAY
                                | MAY_BE_OBJECT
                                | MAY_BE_RESOURCE
                                | MAY_BE_REF) as uint32_t
                            == 0
                    {
                        (*opline).opcode = ZEND_PRE_DEC as uint8_t;
                        (*opline).extended_value = 0 as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    } else if (*(*ssa).ops.offset(op_1 as isize)).op1_def == v
                        && !((*opline).result_type as ::core::ffi::c_int != IS_UNUSED)
                        && (*(*ssa).ops.offset(op_1 as isize)).op1_use >= 0 as ::core::ffi::c_int
                        && (*(*ssa)
                            .var_info
                            .offset((*(*ssa).ops.offset(op_1 as isize)).op1_use as isize))
                        .type_0
                            & (MAY_BE_STRING
                                | MAY_BE_ARRAY
                                | MAY_BE_OBJECT
                                | MAY_BE_RESOURCE
                                | MAY_BE_REF) as uint32_t
                            == 0
                        && (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OP
                        && (*opline).extended_value != ZEND_CONCAT as uint32_t
                    {
                        (*(*ssa).ops.offset(op_1 as isize)).result_def =
                            (*(*ssa).ops.offset(op_1 as isize)).op1_def;
                        (*(*ssa).ops.offset(op_1 as isize)).op1_def = -(1 as ::core::ffi::c_int);
                        (*opline).opcode = (*opline).extended_value as uint8_t;
                        (*opline).extended_value = 0 as uint32_t;
                        (*opline).result_type = (*opline).op1_type;
                        (*opline).result.var = (*opline).op1.var;
                    }
                }
            }
            v += 1;
        }
        if crate::zend_type_core::value_is_nonzero(remove_nops) {
            zend_ssa_remove_nops(op_array, ssa, ctx);
        }
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_DFA_PASS as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_SSA as uint32_t,
            b"after dfa pass\0" as *const u8 as *const ::core::ffi::c_char,
            ssa as *const ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimize_dfa(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut checkpoint: *mut ::core::ffi::c_void = zend_arena_checkpoint((*ctx).arena);
    let mut ssa: zend_ssa = _zend_ssa {
        cfg: _zend_cfg {
            blocks_count: 0,
            edges_count: 0,
            blocks: ::core::ptr::null_mut::<zend_basic_block>(),
            predecessors: ::core::ptr::null_mut::<::core::ffi::c_int>(),
            map: ::core::ptr::null_mut::<uint32_t>(),
            flags: 0,
        },
        vars_count: 0,
        sccs: 0,
        blocks: ::core::ptr::null_mut::<zend_ssa_block>(),
        ops: ::core::ptr::null_mut::<zend_ssa_op>(),
        vars: ::core::ptr::null_mut::<zend_ssa_var>(),
        var_info: ::core::ptr::null_mut::<zend_ssa_var_info>(),
    };
    if zend_dfa_analyze_op_array(op_array, ctx, &raw mut ssa) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        zend_arena_release(&raw mut (*ctx).arena, checkpoint);
        return;
    }
    zend_dfa_optimize_op_array(
        op_array,
        ctx,
        &raw mut ssa,
        ::core::ptr::null_mut::<*mut zend_call_info>(),
    );
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
}
pub const ZEND_DUMP_CFG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_DUMP_SSA: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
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
        if (*zv).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
