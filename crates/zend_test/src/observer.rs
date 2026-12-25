// Round 549: ext/zend_test TU translated mechanically with
// c2rust (see NOTES.md); one of six modules of the standalone
// cdylib crate crates/zend_test. Host Zend/PHP symbols stay
// undefined in the .so and resolve from the loading php binary
// (--export-dynamic, round 519), mirroring a C shared extension.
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
pub struct _zend_mm_heap {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_stack {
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut zend_interrupt_function: Option<
        unsafe extern "C" fn(*mut zend_execute_data) -> (),
    >;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_get_opcode_name(opcode: uint8_t) -> *const ::core::ffi::c_char;
    fn zend_get_opcode_id(name: *const ::core::ffi::c_char, length: size_t) -> uint8_t;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_ini_boolean_displayer_cb(
        ini_entry: *mut zend_ini_entry,
        type_0: ::core::ffi::c_int,
    );
    fn OnUpdateBool(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_add_empty_element(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_internal: Option<
        unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
    >;
    fn zend_set_user_opcode_handler(
        opcode: uint8_t,
        handler: user_opcode_handler_t,
    ) -> zend_result;
    static mut zend_ce_fiber: *mut zend_class_entry;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    static mut zend_test_globals: zend_zend_test_globals;
    fn zend_observer_fcall_register(_: zend_observer_fcall_init);
    fn zend_observer_add_begin_handler(
        function: *mut zend_function,
        begin: zend_observer_fcall_begin_handler,
    );
    fn zend_observer_remove_begin_handler(
        function: *mut zend_function,
        begin: zend_observer_fcall_begin_handler,
        next: *mut zend_observer_fcall_begin_handler,
    ) -> bool;
    fn zend_observer_add_end_handler(
        function: *mut zend_function,
        end: zend_observer_fcall_end_handler,
    );
    fn zend_observer_remove_end_handler(
        function: *mut zend_function,
        end: zend_observer_fcall_end_handler,
        next: *mut zend_observer_fcall_end_handler,
    ) -> bool;
    fn zend_observer_function_declared_register(cb: zend_observer_function_declared_cb);
    fn zend_observer_class_linked_register(cb: zend_observer_class_linked_cb);
    fn zend_observer_fiber_init_register(handler: zend_observer_fiber_init_handler);
    fn zend_observer_fiber_switch_register(handler: zend_observer_fiber_switch_handler);
    fn zend_observer_fiber_destroy_register(
        handler: zend_observer_fiber_destroy_handler,
    );
    fn zend_get_op_array_extension_handle(
        module_name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_var_export_ex(
        struc: *mut zval,
        level: ::core::ffi::c_int,
        buf: *mut smart_str,
    ) -> zend_result;
    fn zend_generator_check_placeholder_frame(
        ptr: *mut zend_execute_data,
    ) -> *mut zend_execute_data;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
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
pub type zend_mm_heap = _zend_mm_heap;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<
    unsafe extern "C" fn(*mut zend_fiber_transfer) -> (),
>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_FIBER_FLAG_DESTROYED: C2RustUnnamed_15 = 4;
pub const ZEND_FIBER_FLAG_BAILOUT: C2RustUnnamed_15 = 2;
pub const ZEND_FIBER_FLAG_THREW: C2RustUnnamed_15 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_test_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub target: *mut zend_test_fiber,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub result: zval,
}
pub type zend_test_fiber = _zend_test_fiber;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_zend_test_globals {
    pub observer_enabled: ::core::ffi::c_int,
    pub observer_show_output: ::core::ffi::c_int,
    pub observer_observe_all: ::core::ffi::c_int,
    pub observer_observe_includes: ::core::ffi::c_int,
    pub observer_observe_functions: ::core::ffi::c_int,
    pub observer_observe_declaring: ::core::ffi::c_int,
    pub observer_observe_function_names: *mut zend_array,
    pub observer_show_return_type: ::core::ffi::c_int,
    pub observer_show_return_value: ::core::ffi::c_int,
    pub observer_show_init_backtrace: ::core::ffi::c_int,
    pub observer_show_opcode: ::core::ffi::c_int,
    pub observer_show_opcode_in_user_handler: *mut ::core::ffi::c_char,
    pub observer_set_vm_interrupt_on_begin: ::core::ffi::c_int,
    pub observer_set_vm_interrupt_on_begin_without_callback: ::core::ffi::c_int,
    pub observer_set_vm_interrupt_on_end: ::core::ffi::c_int,
    pub observer_throw_on_vm_interrupt: bool,
    pub observer_nesting_depth: ::core::ffi::c_int,
    pub observer_fiber_init: ::core::ffi::c_int,
    pub observer_fiber_switch: ::core::ffi::c_int,
    pub observer_fiber_destroy: ::core::ffi::c_int,
    pub observer_execute_internal: ::core::ffi::c_int,
    pub observer_reserve_op_array_handle: ::core::ffi::c_int,
    pub global_weakmap: *mut HashTable,
    pub replace_zend_execute_ex: ::core::ffi::c_int,
    pub register_passes: ::core::ffi::c_int,
    pub rearm_vm_interrupt: bool,
    pub print_stderr_mshutdown: bool,
    pub warn_on_startup: bool,
    pub limit_copy_file_range: zend_long,
    pub observe_opline_in_zendmm: ::core::ffi::c_int,
    pub zend_orig_heap: *mut zend_mm_heap,
    pub zend_test_heap: *mut zend_mm_heap,
    pub active_fiber: *mut zend_test_fiber,
    pub quantity_value: zend_long,
    pub str_test: *mut zend_string,
    pub not_empty_str_test: *mut zend_string,
    pub zend_mm_custom_handlers_enabled: ::core::ffi::c_int,
    pub original_heap: *mut zend_mm_heap,
    pub custom_malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub custom_free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub custom_realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub custom_gc: Option<unsafe extern "C" fn() -> size_t>,
    pub custom_shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()>,
    pub observed_heap: *mut zend_mm_heap,
}
pub type zend_zend_test_globals = _zend_zend_test_globals;
pub type zend_observer_class_linked_cb = Option<
    unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> (),
>;
pub type zend_observer_function_declared_cb = Option<
    unsafe extern "C" fn(*mut zend_op_array, *mut zend_string) -> (),
>;
pub type zend_observer_fiber_destroy_handler = Option<
    unsafe extern "C" fn(*mut zend_fiber_context) -> (),
>;
pub type zend_observer_fiber_switch_handler = Option<
    unsafe extern "C" fn(*mut zend_fiber_context, *mut zend_fiber_context) -> (),
>;
pub type zend_observer_fiber_init_handler = Option<
    unsafe extern "C" fn(*mut zend_fiber_context) -> (),
>;
pub type zend_observer_fcall_end_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_observer_fcall_begin_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type zend_observer_fcall_handlers = _zend_observer_fcall_handlers;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_observer_fcall_handlers {
    pub begin: zend_observer_fcall_begin_handler,
    pub end: zend_observer_fcall_end_handler,
}
pub type zend_observer_fcall_init = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> zend_observer_fcall_handlers,
>;
#[inline(always)]
unsafe extern "C" fn zend_atomic_bool_store_ex(
    mut obj: *mut zend_atomic_bool,
    mut desired: bool,
) {
    // Stable equivalent of core::intrinsics::atomic_store_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)
        .store(desired, ::core::sync::atomic::Ordering::SeqCst);
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_VM_LAST_OPCODE: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
pub const MODULE_TEMPORARY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_SHUTDOWN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_hash_destroy(array as *mut HashTable);
            if zval_gc_flags((*array).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
pub const ZEND_USER_OPCODE_DISPATCH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_fiber_from_context(
    mut context: *mut zend_fiber_context,
) -> *mut zend_fiber {
    return (context as *mut ::core::ffi::c_char)
        .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut zend_fiber;
}
unsafe extern "C" fn observer_show_opcode_in_user_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_show_output) {
        php_printf(
            b"%*s<!-- opcode: '%s' in user handler -->\n\0" as *const u8
                as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            zend_get_opcode_name((*(*execute_data).opline).opcode),
        );
    }
    return ZEND_USER_OPCODE_DISPATCH;
}
unsafe extern "C" fn observer_set_user_opcode_handler(
    mut opcode_names: *const ::core::ffi::c_char,
    mut handler: user_opcode_handler_t,
) {
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = opcode_names;
    loop {
        if *e as ::core::ffi::c_int == ' ' as i32
            || *e as ::core::ffi::c_int == ',' as i32
            || *e as ::core::ffi::c_int == '\0' as i32
        {
            if php_zend_type_core::ptr_is_present(s.is_null()) {
                let mut opcode: uint8_t = zend_get_opcode_id(
                    s,
                    e.offset_from(s) as ::core::ffi::c_long as size_t,
                );
                if opcode as ::core::ffi::c_int <= ZEND_VM_LAST_OPCODE {
                    zend_set_user_opcode_handler(opcode, handler);
                } else {
                    zend_error(
                        E_WARNING,
                        b"Invalid opcode name %.*s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        e.offset_from(s) as ::core::ffi::c_long as ::core::ffi::c_int,
                        e,
                    );
                }
                s = ::core::ptr::null::<::core::ffi::c_char>();
            }
        } else if php_zend_type_core::ptr_is_absent(s.is_null()) {
            s = e;
        }
        if *e as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        e = e.offset(1);
    };
}
unsafe extern "C" fn observer_show_opcode(mut execute_data: *mut zend_execute_data) {
    if php_zend_type_core::value_is_zero(zend_test_globals.observer_show_opcode)
        || !((*(*execute_data).func).type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION)
    {
        return;
    }
    php_printf(
        b"%*s<!-- opcode: '%s' -->\n\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        zend_get_opcode_name((*(*execute_data).opline).opcode),
    );
}
#[inline]
unsafe extern "C" fn assert_observer_opline(mut execute_data: *mut zend_execute_data) {}
unsafe extern "C" fn observer_begin(mut execute_data: *mut zend_execute_data) {
    assert_observer_opline(execute_data);
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_set_vm_interrupt_on_begin)
        || php_zend_type_core::value_is_nonzero(zend_test_globals.observer_set_vm_interrupt_on_begin_without_callback)
    {
        zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
    }
    if php_zend_type_core::value_is_zero(zend_test_globals.observer_show_output) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*execute_data).func.is_null())
        && !(*(*execute_data).func).common.function_name.is_null()
    {
        if !(*(*execute_data).func).common.scope.is_null() {
            php_printf(
                b"%*s<%s::%s>\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*execute_data).func).common.scope).name).val
                    as *mut ::core::ffi::c_char,
                &raw mut (*(*(*execute_data).func).common.function_name).val
                    as *mut ::core::ffi::c_char,
            );
        } else {
            php_printf(
                b"%*s<%s>\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*execute_data).func).common.function_name).val
                    as *mut ::core::ffi::c_char,
            );
        }
    } else {
        php_printf(
            b"%*s<file '%s'>\n\0" as *const u8 as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*execute_data).func).op_array.filename).val
                as *mut ::core::ffi::c_char,
        );
    }
    zend_test_globals.observer_nesting_depth += 1;
    observer_show_opcode(execute_data);
}
unsafe extern "C" fn get_retval_info(mut retval: *mut zval, mut buf: *mut smart_str) {
    if php_zend_type_core::value_is_zero(zend_test_globals.observer_show_return_type)
        && php_zend_type_core::value_is_zero(zend_test_globals.observer_show_return_value)
    {
        return;
    }
    smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        smart_str_appendl(
            buf,
            b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        );
    } else if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_show_return_value) {
        if zval_get_type(retval) as ::core::ffi::c_int == IS_OBJECT {
            smart_str_appendl(
                buf,
                b"object(\0" as *const u8 as *const ::core::ffi::c_char,
                7 as size_t,
            );
            smart_str_append(buf, (*(*(*retval).value.obj).ce).name);
            smart_str_appendl(
                buf,
                b")#\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            smart_str_append_long(buf, (*(*retval).value.obj).handle as zend_long);
        } else {
            php_var_export_ex(
                retval,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth
                    + 3 as ::core::ffi::c_int,
                buf,
            );
        }
    } else if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_show_return_type) {
        smart_str_appends(buf, zend_zval_type_name(retval));
    }
    smart_str_0(buf);
}
unsafe extern "C" fn observer_end(
    mut execute_data: *mut zend_execute_data,
    mut retval: *mut zval,
) {
    assert_observer_opline(execute_data);
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_set_vm_interrupt_on_end)
        && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
    {
        zend_test_globals.observer_throw_on_vm_interrupt = true_0 != 0;
        zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
    }
    if php_zend_type_core::value_is_zero(zend_test_globals.observer_show_output) {
        return;
    }
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        php_printf(
            b"%*s<!-- Exception: %s -->\n\0" as *const u8 as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*executor_globals.exception).ce).name).val
                as *mut ::core::ffi::c_char,
        );
    }
    observer_show_opcode(execute_data);
    zend_test_globals.observer_nesting_depth -= 1;
    if php_zend_type_core::ptr_is_present((*execute_data).func.is_null())
        && !(*(*execute_data).func).common.function_name.is_null()
    {
        let mut retval_info: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        get_retval_info(retval, &raw mut retval_info);
        if !(*(*execute_data).func).common.scope.is_null() {
            php_printf(
                b"%*s</%s::%s%s>\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*execute_data).func).common.scope).name).val
                    as *mut ::core::ffi::c_char,
                &raw mut (*(*(*execute_data).func).common.function_name).val
                    as *mut ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(retval_info.s.is_null()) {
                    &raw mut (*retval_info.s).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else {
            php_printf(
                b"%*s</%s%s>\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*execute_data).func).common.function_name).val
                    as *mut ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(retval_info.s.is_null()) {
                    &raw mut (*retval_info.s).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        smart_str_free(&raw mut retval_info);
    } else {
        php_printf(
            b"%*s</file '%s'>\n\0" as *const u8 as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*execute_data).func).op_array.filename).val
                as *mut ::core::ffi::c_char,
        );
    };
}
static mut zend_test_prev_interrupt_function: Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
> = None;
unsafe extern "C" fn zend_test_interrupt_function(
    mut execute_data: *mut zend_execute_data,
) {
    if zend_test_prev_interrupt_function.is_some() {
        zend_test_prev_interrupt_function
            .expect("non-null function pointer")(execute_data);
    }
    if zend_test_globals.observer_throw_on_vm_interrupt {
        zend_test_globals.observer_throw_on_vm_interrupt = false_0 != 0;
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"VM interrupt\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
    }
}
unsafe extern "C" fn observer_show_init(mut fbc: *mut zend_function) {
    if php_zend_type_core::ptr_is_present((*fbc).common.function_name.is_null()) {
        if php_zend_type_core::ptr_is_present((*fbc).common.scope.is_null()) {
            php_printf(
                b"%*s<!-- init %s::%s() -->\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*fbc).common.scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
            );
        } else {
            php_printf(
                b"%*s<!-- init %s() -->\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
            );
        }
    } else {
        php_printf(
            b"%*s<!-- init '%s' -->\n\0" as *const u8 as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present((*fbc).op_array.filename.is_null()) {
                &raw mut (*(*fbc).op_array.filename).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"[no active file]\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    };
}
unsafe extern "C" fn observer_show_init_backtrace(
    mut execute_data: *mut zend_execute_data,
) {
    let mut ex: *mut zend_execute_data = execute_data;
    php_printf(
        b"%*s<!--\n\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    loop {
        if php_zend_type_core::ptr_is_absent((*ex).func.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            ex = zend_generator_check_placeholder_frame(ex);
        }
        let mut fbc: *mut zend_function = (*ex).func;
        let mut indent: ::core::ffi::c_int = 2 as ::core::ffi::c_int
            * zend_test_globals.observer_nesting_depth + 4 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present((*fbc).common.function_name.is_null()) {
            if php_zend_type_core::ptr_is_present((*fbc).common.scope.is_null()) {
                php_printf(
                    b"%*s%s::%s()\n\0" as *const u8 as *const ::core::ffi::c_char,
                    indent,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*fbc).common.scope).name).val
                        as *mut ::core::ffi::c_char,
                    &raw mut (*(*fbc).common.function_name).val
                        as *mut ::core::ffi::c_char,
                );
            } else {
                php_printf(
                    b"%*s%s()\n\0" as *const u8 as *const ::core::ffi::c_char,
                    indent,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*fbc).common.function_name).val
                        as *mut ::core::ffi::c_char,
                );
            }
        } else {
            php_printf(
                b"%*s{main} %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                indent,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present((*fbc).op_array.filename.is_null()) {
                    &raw mut (*(*fbc).op_array.filename).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"[no active file]\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        ex = (*ex).prev_execute_data;
        if php_zend_type_core::ptr_is_absent(ex.is_null()) {
            break;
        }
    }
    php_printf(
        b"%*s-->\n\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn observer_fcall_init(
    mut execute_data: *mut zend_execute_data,
) -> zend_observer_fcall_handlers {
    let mut fbc: *mut zend_function = (*execute_data).func;
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_show_output) {
        observer_show_init(fbc);
        if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_show_init_backtrace) {
            observer_show_init_backtrace(execute_data);
        }
        observer_show_opcode(execute_data);
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_observe_all) {
        return _zend_observer_fcall_handlers {
            begin: Some(
                observer_begin as unsafe extern "C" fn(*mut zend_execute_data) -> (),
            ),
            end: Some(
                observer_end
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
        }
    } else if php_zend_type_core::ptr_is_present((*fbc).common.function_name.is_null()) {
        if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_observe_functions) {
            return _zend_observer_fcall_handlers {
                begin: Some(
                    observer_begin as unsafe extern "C" fn(*mut zend_execute_data) -> (),
                ),
                end: Some(
                    observer_end
                        as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
                ),
            }
        } else if zend_hash_exists(
            zend_test_globals.observer_observe_function_names,
            (*fbc).common.function_name as *mut zend_string,
        ) {
            return _zend_observer_fcall_handlers {
                begin: Some(
                    observer_begin as unsafe extern "C" fn(*mut zend_execute_data) -> (),
                ),
                end: Some(
                    observer_end
                        as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
                ),
            }
        }
    } else if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_observe_includes) {
        return _zend_observer_fcall_handlers {
            begin: Some(
                observer_begin as unsafe extern "C" fn(*mut zend_execute_data) -> (),
            ),
            end: Some(
                observer_end
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
        }
    }
    return _zend_observer_fcall_handlers {
        begin: None,
        end: None,
    };
}
unsafe extern "C" fn fiber_init_observer(mut initializing: *mut zend_fiber_context) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_fiber_init) {
        php_printf(
            b"<!-- alloc: %p -->\n\0" as *const u8 as *const ::core::ffi::c_char,
            initializing,
        );
    }
}
unsafe extern "C" fn fiber_destroy_observer(mut destroying: *mut zend_fiber_context) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_fiber_destroy) {
        php_printf(
            b"<!-- destroy: %p -->\n\0" as *const u8 as *const ::core::ffi::c_char,
            destroying,
        );
    }
}
unsafe extern "C" fn fiber_address_observer(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_fiber_switch) {
        php_printf(
            b"<!-- switching from fiber %p to %p -->\n\0" as *const u8
                as *const ::core::ffi::c_char,
            from,
            to,
        );
    }
}
unsafe extern "C" fn fiber_enter_observer(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_fiber_switch) {
        if (*to).status as ::core::ffi::c_uint
            == ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_printf(
                b"<init '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                to,
            );
        } else if (*to).kind == zend_ce_fiber as *mut ::core::ffi::c_void {
            let mut fiber: *mut zend_fiber = zend_fiber_from_context(to);
            if (*fiber).caller != from {
                return;
            }
            if php_zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int)
            {
                php_printf(
                    b"<destroying '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    to,
                );
            } else if (*to).status as ::core::ffi::c_uint
                != ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                php_printf(
                    b"<resume '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    to,
                );
            }
        }
    }
}
unsafe extern "C" fn fiber_suspend_observer(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_fiber_switch) {
        if (*from).status as ::core::ffi::c_uint
            == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut fiber: *mut zend_fiber = if (*from).kind
                == zend_ce_fiber as *mut ::core::ffi::c_void
            {
                zend_fiber_from_context(from)
            } else {
                ::core::ptr::null_mut::<zend_fiber>()
            };
            if php_zend_type_core::ptr_is_present(fiber.is_null())
                && php_zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_THREW as ::core::ffi::c_int)
            {
                php_printf(
                    b"<threw '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    from,
                );
            } else if php_zend_type_core::ptr_is_present(fiber.is_null())
                && php_zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int)
            {
                php_printf(
                    b"<destroyed '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    from,
                );
            } else {
                php_printf(
                    b"<returned '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    from,
                );
            }
        } else if (*from).kind == zend_ce_fiber as *mut ::core::ffi::c_void {
            let mut fiber_0: *mut zend_fiber = zend_fiber_from_context(from);
            if php_zend_type_core::ptr_is_absent((*fiber_0).caller.is_null()) {
                php_printf(
                    b"<suspend '%p'>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    from,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn declared_function_observer(
    mut op_array: *mut zend_op_array,
    mut name: *mut zend_string,
) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_observe_declaring) {
        php_printf(
            b"%*s<!-- declared function '%s' -->\n\0" as *const u8
                as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn declared_class_observer(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
) {
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_observe_declaring) {
        php_printf(
            b"%*s<!-- declared class '%s' -->\n\0" as *const u8
                as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
    }
}
static mut zend_test_prev_execute_internal: Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
> = None;
unsafe extern "C" fn zend_test_execute_internal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fbc: *mut zend_function = (*execute_data).func;
    if php_zend_type_core::ptr_is_present((*fbc).common.function_name.is_null()) {
        if php_zend_type_core::ptr_is_present((*fbc).common.scope.is_null()) {
            php_printf(
                b"%*s<!-- internal enter %s::%s() -->\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*fbc).common.scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
            );
        } else {
            php_printf(
                b"%*s<!-- internal enter %s() -->\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
            );
        }
    } else if (*fbc).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        php_printf(
            b"%*s<!-- internal enter '%s' -->\n\0" as *const u8
                as *const ::core::ffi::c_char,
            2 as ::core::ffi::c_int * zend_test_globals.observer_nesting_depth,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*fbc).op_array.filename).val as *mut ::core::ffi::c_char,
        );
    }
    if zend_test_prev_execute_internal.is_some() {
        zend_test_prev_execute_internal
            .expect("non-null function pointer")(execute_data, return_value);
    } else {
        (*fbc)
            .internal_function
            .handler
            .expect("non-null function pointer")(execute_data, return_value);
    };
}
unsafe extern "C" fn zend_test_observer_OnUpdateCommaList(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut *mut zend_array = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize) as *mut *mut zend_array;
    let mut funcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::value_is_zero(zend_test_globals.observer_enabled) {
        return FAILURE as ::core::ffi::c_int;
    }
    if stage != PHP_INI_STAGE_STARTUP && stage != PHP_INI_STAGE_ACTIVATE
        && stage != PHP_INI_STAGE_DEACTIVATE && stage != PHP_INI_STAGE_SHUTDOWN
    {
        let mut __ht: *const HashTable = *p;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                funcname = __key;
                func = zend_hash_find_ptr(
                    executor_globals.function_table,
                    funcname as *mut zend_string,
                ) as *mut zend_function;
                if php_zend_type_core::ptr_is_present(func.is_null()) {
                    let mut old_handler: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
                        ::core::ffi::c_void,
                    >();
                    zend_observer_remove_begin_handler(
                        func,
                        Some(
                            observer_begin
                                as unsafe extern "C" fn(*mut zend_execute_data) -> (),
                        ),
                        &raw mut old_handler as *mut zend_observer_fcall_begin_handler,
                    );
                    zend_observer_remove_end_handler(
                        func,
                        Some(
                            observer_end
                                as unsafe extern "C" fn(
                                    *mut zend_execute_data,
                                    *mut zval,
                                ) -> (),
                        ),
                        &raw mut old_handler as *mut zend_observer_fcall_end_handler,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    zend_hash_clean(*p);
    if php_zend_type_core::ptr_is_present(new_value.is_null()) && php_zend_type_core::value_is_nonzero((*new_value).len) {
        let mut start: *const ::core::ffi::c_char = &raw mut (*new_value).val
            as *mut ::core::ffi::c_char;
        let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        loop {
            ptr = strchr(start, ',' as i32);
            if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                break;
            }
            let mut str: *mut zend_string = zend_string_init(
                start,
                ptr.offset_from(start) as ::core::ffi::c_long as size_t,
                1 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_hash_add_empty_element(*p, str as *mut zend_string);
            zend_string_release(str as *mut zend_string);
            start = ptr.offset(1 as ::core::ffi::c_int as isize);
        }
        let mut str_0: *mut zend_string = zend_string_init(
            start,
            (&raw mut (*new_value).val as *mut ::core::ffi::c_char)
                .offset((*new_value).len as isize)
                .offset_from(start) as ::core::ffi::c_long as size_t,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_hash_add_empty_element(*p, str_0 as *mut zend_string);
        zend_string_release(str_0 as *mut zend_string);
        if stage != PHP_INI_STAGE_STARTUP && stage != PHP_INI_STAGE_ACTIVATE
            && stage != PHP_INI_STAGE_DEACTIVATE && stage != PHP_INI_STAGE_SHUTDOWN
        {
            let mut __ht_0: *const HashTable = *p;
            let mut __h_0: zend_ulong = 0;
            let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut _idx_0: uint32_t = 0 as uint32_t;
            let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                as *mut ::core::ffi::c_char)
                .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
            let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
            while php_zend_type_core::value_is_positive(_count_0) {
                let mut _z_0: *mut zval = __z_0;
                if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    __z_0 = __z_0.offset(1);
                    __h_0 = _idx_0 as zend_ulong;
                    _idx_0 = _idx_0.wrapping_add(1);
                } else {
                    let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                    __z_0 = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val
                        as *mut zval;
                    __h_0 = (*_p_0).h;
                    __key_0 = (*_p_0).key as *mut zend_string;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_0 = (*_z_0).value.zv as *mut zval;
                    }
                }
                if !((zval_get_type(_z_0) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    funcname = __key_0;
                    func = zend_hash_find_ptr(
                        executor_globals.function_table,
                        funcname as *mut zend_string,
                    ) as *mut zend_function;
                    if php_zend_type_core::ptr_is_present(func.is_null()) {
                        zend_observer_add_begin_handler(
                            func,
                            Some(
                                observer_begin
                                    as unsafe extern "C" fn(*mut zend_execute_data) -> (),
                            ),
                        );
                        zend_observer_add_end_handler(
                            func,
                            Some(
                                observer_end
                                    as unsafe extern "C" fn(
                                        *mut zend_execute_data,
                                        *mut zval,
                                    ) -> (),
                            ),
                        );
                    }
                }
                _count_0 = _count_0.wrapping_sub(1);
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
static mut ini_entries: [zend_ini_entry_def; 21] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 21];
#[no_mangle]
pub unsafe extern "C" fn zend_test_observer_init(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    if type_0 != MODULE_TEMPORARY {
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
        if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_enabled) {
            if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_reserve_op_array_handle) {
                zend_get_op_array_extension_handle(
                    b"zend_test\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            zend_observer_fcall_register(
                Some(
                    observer_fcall_init
                        as unsafe extern "C" fn(
                            *mut zend_execute_data,
                        ) -> zend_observer_fcall_handlers,
                ),
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_enabled)
        && php_zend_type_core::ptr_is_present(zend_test_globals.observer_show_opcode_in_user_handler.is_null())
    {
        observer_set_user_opcode_handler(
            zend_test_globals.observer_show_opcode_in_user_handler,
            Some(
                observer_show_opcode_in_user_handler
                    as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
            ),
        );
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_enabled) {
        zend_observer_fiber_init_register(
            Some(
                fiber_init_observer
                    as unsafe extern "C" fn(*mut zend_fiber_context) -> (),
            ),
        );
        zend_observer_fiber_switch_register(
            Some(
                fiber_address_observer
                    as unsafe extern "C" fn(
                        *mut zend_fiber_context,
                        *mut zend_fiber_context,
                    ) -> (),
            ),
        );
        zend_observer_fiber_switch_register(
            Some(
                fiber_enter_observer
                    as unsafe extern "C" fn(
                        *mut zend_fiber_context,
                        *mut zend_fiber_context,
                    ) -> (),
            ),
        );
        zend_observer_fiber_switch_register(
            Some(
                fiber_suspend_observer
                    as unsafe extern "C" fn(
                        *mut zend_fiber_context,
                        *mut zend_fiber_context,
                    ) -> (),
            ),
        );
        zend_observer_fiber_destroy_register(
            Some(
                fiber_destroy_observer
                    as unsafe extern "C" fn(*mut zend_fiber_context) -> (),
            ),
        );
        zend_observer_function_declared_register(
            Some(
                declared_function_observer
                    as unsafe extern "C" fn(*mut zend_op_array, *mut zend_string) -> (),
            ),
        );
        zend_observer_class_linked_register(
            Some(
                declared_class_observer
                    as unsafe extern "C" fn(
                        *mut zend_class_entry,
                        *mut zend_string,
                    ) -> (),
            ),
        );
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_execute_internal) {
        zend_test_prev_execute_internal = zend_execute_internal;
        zend_execute_internal = Some(
            zend_test_execute_internal
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
    }
    if php_zend_type_core::value_is_nonzero(zend_test_globals.observer_set_vm_interrupt_on_begin)
        || php_zend_type_core::value_is_nonzero(zend_test_globals.observer_set_vm_interrupt_on_end)
    {
        zend_test_prev_interrupt_function = zend_interrupt_function;
        zend_interrupt_function = Some(
            zend_test_interrupt_function
                as unsafe extern "C" fn(*mut zend_execute_data) -> (),
        ) as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_test_observer_shutdown(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    if zend_interrupt_function
        == Some(
            zend_test_interrupt_function
                as unsafe extern "C" fn(*mut zend_execute_data) -> (),
        )
    {
        zend_interrupt_function = zend_test_prev_interrupt_function;
        zend_test_prev_interrupt_function = None;
    }
    if type_0 != MODULE_TEMPORARY {
        zend_unregister_ini_entries_ex(module_number, type_0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_test_observer_ginit(
    mut zend_test_globals_0: *mut zend_zend_test_globals,
) {
    (*zend_test_globals_0).observer_observe_function_names = malloc(
        ::core::mem::size_of::<HashTable>() as size_t,
    ) as *mut zend_array;
    _zend_hash_init(
        (*zend_test_globals_0).observer_observe_function_names as *mut HashTable,
        8 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_test_observer_gshutdown(
    mut zend_test_globals_0: *mut zend_zend_test_globals,
) {
    zend_hash_release(
        (*zend_test_globals_0).observer_observe_function_names as *mut zend_array,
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
        current_block_11 = 16197146833075487753;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 16197146833075487753;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        16197146833075487753 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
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
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const PHP_INI_STAGE_STARTUP: ::core::ffi::c_int = ZEND_INI_STAGE_STARTUP;
pub const PHP_INI_STAGE_SHUTDOWN: ::core::ffi::c_int = ZEND_INI_STAGE_SHUTDOWN;
pub const PHP_INI_STAGE_ACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE;
pub const PHP_INI_STAGE_DEACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_DEACTIVATE;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_SEQ_CST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"zend_test.observer.enabled\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_output\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 4 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.observe_all\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.observe_includes\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 12 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.observe_functions\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.observe_declaring\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 20 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.observe_function_names\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                zend_test_observer_OnUpdateCommaList
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_return_type\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 32 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_return_value\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 36 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_init_backtrace\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_opcode\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 44 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.show_opcode_in_user_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 47]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.set_vm_interrupt_on_begin\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 56 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.set_vm_interrupt_on_begin_without_callback\0"
                as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 60 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.set_vm_interrupt_on_end\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 64 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.fiber_init\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 76 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.fiber_switch\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 80 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.fiber_destroy\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 84 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.execute_internal\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 88 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend_test.observer.reserve_op_array_handle\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 92 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_test_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_1,
            mh_arg2: NULL_1,
            mh_arg3: NULL_1,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
