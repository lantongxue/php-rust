#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
#[repr(C)]
pub struct _zend_ini_entry { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_unserialize_data { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_serialize_data { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_strtod_bigint { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_fiber { _private: [u8; 0] }
#[repr(C)]
pub struct _zend_fiber_context { _private: [u8; 0] }
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_check_property_access(
        zobj: *const zend_object,
        prop_info_name: *mut zend_string,
        is_dynamic: bool,
    ) -> zend_result;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_lazy_object_init(obj: *mut zend_object) -> *mut zend_object;
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_iterator_init(iter: *mut zend_object_iterator);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static zend_empty_array: HashTable;
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_lookup(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_move_forward_ex(ht: *const HashTable, pos: *mut HashPosition) -> zend_result;
    fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_data_ex(ht: *const HashTable, pos: *const HashPosition) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_hash_iterator_add(ht: *mut HashTable, pos: HashPosition) -> uint32_t;
    fn zend_hash_iterator_pos(idx: uint32_t, ht: *mut HashTable) -> HashPosition;
    fn zend_hash_iterator_del(idx: uint32_t);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    static mut executor_globals: zend_executor_globals;
    fn zend_ref_add_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *mut zend_property_info,
    );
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
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: C2RustUnnamed_15 = 1;
pub const ZEND_PROPERTY_HOOK_GET: C2RustUnnamed_15 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_hooked_object_iterator {
    pub it: zend_object_iterator,
    pub by_ref: bool,
    pub declared_props_done: bool,
    pub declared_props: zval,
    pub dynamic_props_done: bool,
    pub dynamic_prop_offset: uint32_t,
    pub dynamic_prop_it: uint32_t,
    pub current_key: zval,
    pub current_data: zval,
}
pub type zend_executor_globals = _zend_executor_globals;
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
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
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
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    return zend_object_is_lazy(obj);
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
pub const HASH_FLAG_HAS_EMPTY_IND: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> zend_result {
    return (if zend_hash_get_current_key_type_ex(ht, pos) as ::core::ffi::c_uint
        == HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements(mut ht: *const HashTable) -> zend_result {
    return zend_hash_has_more_elements_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data(mut ht: *const HashTable) -> *mut zval {
    return zend_hash_get_current_data_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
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
unsafe extern "C" fn zend_get_gc_buffer_add_zval(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut zv: *mut zval,
) {
    if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
        if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let mut _z1: *mut zval = (*gc_buffer).cur;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
}
unsafe extern "C" fn zho_find_dynamic_prop_offset(mut properties: *mut zend_array) -> uint32_t {
    let mut offset: uint32_t = 0 as uint32_t;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = properties;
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
            value = _z;
            if zval_get_type(value) as ::core::ffi::c_int != IS_INDIRECT {
                break;
            }
            offset = offset.wrapping_add(1);
        }
        _p = _p.offset(1);
    }
    return offset;
}
unsafe extern "C" fn zho_build_properties_ex(
    mut zobj: *mut zend_object,
    mut check_access: bool,
    mut force_ptr: bool,
    mut include_dynamic_props: bool,
) -> *mut zend_array {
    let mut ce: *mut zend_class_entry = (*zobj).ce as *mut zend_class_entry;
    let mut properties: *mut zend_array = if 0 != 0 {
        if (if crate::zend_type_core::value_is_nonzero(include_dynamic_props as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) {
            zend_hash_num_elements((*zobj).properties)
        } else {
            (*ce).default_properties_count as uint32_t
        }) <= HT_MIN_SIZE as uint32_t
        {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(
                if crate::zend_type_core::value_is_nonzero(include_dynamic_props as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*zobj).properties.is_null())
                {
                    zend_hash_num_elements((*zobj).properties)
                } else {
                    (*ce).default_properties_count as uint32_t
                },
            ) as *mut zend_array
        }
    } else {
        _zend_new_array(
            if crate::zend_type_core::value_is_nonzero(include_dynamic_props as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) {
                zend_hash_num_elements((*zobj).properties)
            } else {
                (*ce).default_properties_count as uint32_t
            },
        ) as *mut zend_array
    };
    zend_hash_real_init_mixed(properties as *mut HashTable);
    let mut parent_count: int32_t = 0 as int32_t;
    let mut pce: *mut zend_class_entry = ce;
    while crate::zend_type_core::ptr_is_present(pce.is_null()) {
        parent_count += 1;
        pce = (*pce).c2rust_unnamed.parent as *mut zend_class_entry;
    }
    let mut parents: *mut *mut zend_class_entry = (if 0 != 0 {
        if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul(parent_count as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                    .wrapping_mul(parent_count as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                    .wrapping_mul(parent_count as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                .wrapping_mul(parent_count as size_t),
        )
    }) as *mut *mut zend_class_entry;
    let mut i: int32_t = 0 as int32_t;
    let mut pce_0: *mut zend_class_entry = ce;
    while crate::zend_type_core::ptr_is_present(pce_0.is_null()) {
        let fresh0 = i;
        i = i + 1;
        let ref mut fresh1 = *parents.offset(fresh0 as isize);
        *fresh1 = pce_0;
        pce_0 = (*pce_0).c2rust_unnamed.parent as *mut zend_class_entry;
    }
    i -= 1;
    while crate::zend_type_core::value_is_nonnegative(i) {
        let mut pce_1: *mut zend_class_entry = *parents.offset(i as isize);
        let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut __ht: *const HashTable = &raw mut (*pce_1).properties_info;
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
                prop_info = (*_z).value.ptr as *mut zend_property_info;
                if !(crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_STATIC as uint32_t)) {
                    if !(crate::zend_type_core::ptr_is_absent((*prop_info).hooks.is_null())
                        && crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t))
                    {
                        let mut property_name: *mut zend_string = (*prop_info).name;
                        if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_PROTECTED as uint32_t) {
                            let mut tmp: *const ::core::ffi::c_char =
                                zend_get_unmangled_property_name(property_name);
                            let mut unmangled_name: *mut zend_string =
                                zend_string_init(tmp, strlen(tmp), false_0 != 0)
                                    as *mut zend_string;
                            let mut child_prop_info: *mut zend_property_info = zend_hash_find_ptr(
                                &raw mut (*ce).properties_info,
                                unmangled_name as *mut zend_string,
                            )
                                as *mut zend_property_info;
                            if crate::zend_type_core::ptr_is_present(child_prop_info.is_null())
                                && crate::zend_type_core::flags_any_set((*child_prop_info).flags, ZEND_ACC_PUBLIC as uint32_t)
                            {
                                property_name = unmangled_name;
                            } else {
                                zend_string_release(unmangled_name as *mut zend_string);
                            }
                        }
                        if !(crate::zend_type_core::value_is_nonzero(check_access as ::core::ffi::c_int)
                            && zend_check_property_access(zobj, property_name, false_0 != 0)
                                as ::core::ffi::c_int
                                == FAILURE as ::core::ffi::c_int)
                        {
                            if crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) || crate::zend_type_core::value_is_nonzero(force_ptr as ::core::ffi::c_int)
                            {
                                zend_hash_update_ptr(
                                    properties as *mut HashTable,
                                    property_name as *mut zend_string,
                                    prop_info as *mut ::core::ffi::c_void,
                                );
                            } else {
                                if (zval_get_type(
                                    (zobj as *mut ::core::ffi::c_char)
                                        .offset((*prop_info).offset as isize)
                                        as *mut zval,
                                ) as ::core::ffi::c_int
                                    == 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    (*properties).u.flags |= HASH_FLAG_HAS_EMPTY_IND as uint32_t;
                                }
                                let mut tmp_0: *mut zval = zend_hash_lookup(
                                    properties as *mut HashTable,
                                    property_name as *mut zend_string,
                                )
                                    as *mut zval;
                                (*tmp_0).value.zv = (zobj as *mut ::core::ffi::c_char)
                                    .offset((*prop_info).offset as isize)
                                    as *mut zval
                                    as *mut zval;
                                (*tmp_0).u1.type_info = IS_INDIRECT as uint32_t;
                            }
                        }
                        if property_name != (*prop_info).name {
                            zend_string_release(property_name as *mut zend_string);
                        }
                    }
                }
            }
            _p = _p.offset(1);
        }
        i -= 1;
    }
    _efree(parents as *mut ::core::ffi::c_void);
    if crate::zend_type_core::value_is_nonzero(include_dynamic_props as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) {
        let mut prop_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut prop_value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht_0: *const HashTable = (*zobj).properties;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
        while crate::zend_type_core::value_is_positive(_count) {
            let mut _z_0: *mut zval = __z;
            if crate::zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p_0).h;
                __key = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                prop_name = __key;
                prop_value = _z_0;
                if !(zval_get_type(prop_value) as ::core::ffi::c_int == IS_INDIRECT) {
                    let mut tmp_1: *mut zval = zend_hash_add_new(
                        properties as *mut HashTable,
                        prop_name as *mut zend_string,
                        prop_value as *mut zval,
                    ) as *mut zval;
                    let mut _pz: *mut zval = tmp_1;
                    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    return properties;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hooked_object_build_properties(
    mut zobj: *mut zend_object,
) -> *mut zend_array {
    if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zobj = zend_lazy_object_init(zobj);
        if crate::zend_type_core::ptr_is_absent(zobj.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return &raw const zend_empty_array as *mut zend_array;
        }
    }
    return zho_build_properties_ex(zobj, false_0 != 0, false_0 != 0, true_0 != 0);
}
unsafe extern "C" fn zho_dynamic_it_init(mut hooked_iter: *mut zend_hooked_object_iterator) {
    let mut zobj: *mut zend_object = (*hooked_iter).it.data.value.obj as *mut zend_object;
    let mut properties: *mut zend_array = (*(*zobj).handlers)
        .get_properties
        .expect("non-null function pointer")(zobj)
        as *mut zend_array;
    (*hooked_iter).dynamic_props_done = false_0 != 0;
    (*hooked_iter).dynamic_prop_offset = zho_find_dynamic_prop_offset(properties);
    (*hooked_iter).dynamic_prop_it = zend_hash_iterator_add(
        properties as *mut HashTable,
        (*hooked_iter).dynamic_prop_offset as HashPosition,
    );
}
unsafe extern "C" fn zho_declared_it_fetch_current(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    let mut zobj: *mut zend_object = (*iter).data.value.obj as *mut zend_object;
    let mut properties: *mut zend_array =
        (*hooked_iter).declared_props.value.arr as *mut zend_array;
    let mut prop_info: *mut zend_property_info =
        (*zend_hash_get_current_data(properties)).value.ptr as *mut zend_property_info;
    if crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) {
        let mut get: *mut zend_function = *(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize);
        if crate::zend_type_core::ptr_is_absent(get.is_null()) && crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
            return;
        }
        if crate::zend_type_core::value_is_nonzero((*hooked_iter).by_ref as ::core::ffi::c_int)
            && (crate::zend_type_core::ptr_is_absent(get.is_null())
                || crate::zend_type_core::flags_are_clear((*get).common.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t))
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot create reference to property %s::$%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                zend_get_unmangled_property_name((*prop_info).name),
            );
            return;
        }
        let mut unmangled_name: *mut zend_string = (*prop_info).name;
        if *(&raw mut (*unmangled_name).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
        {
            let mut tmp: *const ::core::ffi::c_char =
                zend_get_unmangled_property_name(unmangled_name);
            unmangled_name = zend_string_init(tmp, strlen(tmp), false_0 != 0) as *mut zend_string;
        }
        let mut value: *mut zval = zend_read_property_ex(
            (*prop_info).ce,
            zobj,
            unmangled_name,
            true_0 != 0,
            &raw mut (*hooked_iter).current_data,
        );
        if unmangled_name != (*prop_info).name {
            zend_string_release(unmangled_name as *mut zend_string);
        }
        if value == &raw mut executor_globals.uninitialized_zval {
            return;
        } else if value != &raw mut (*hooked_iter).current_data {
            let mut _z1: *mut zval = &raw mut (*hooked_iter).current_data;
            let mut _z2: *const zval = value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        }
    } else {
        let mut property: *mut zval =
            (zobj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize) as *mut zval;
        if zval_get_type(property) as ::core::ffi::c_int == IS_INDIRECT {
            property = (*property).value.zv as *mut zval;
        }
        if zval_get_type(property) as ::core::ffi::c_int == IS_UNDEF {
            return;
        }
        if !(*hooked_iter).by_ref {
            if (zval_get_type(property) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                property = &raw mut (*(*property).value.ref_0).val as *mut zval;
            }
        } else if zval_get_type(property) as ::core::ffi::c_int != IS_REFERENCE {
            if ((*prop_info).flags
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Cannot acquire reference to readonly property %s::$%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*prop_info).ce).name).val as *mut ::core::ffi::c_char,
                    zend_get_unmangled_property_name((*prop_info).name),
                );
                return;
            }
            let mut __zv: *mut zval = property;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
                let mut _ref: *mut zend_reference = (if 0 != 0 {
                    if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                }) as *mut zend_reference;
                zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                let mut _z1_0: *mut zval = &raw mut (*_ref).val;
                let mut _z2_0: *const zval = __zv;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                (*__zv).value.ref_0 = _ref;
                (*__zv).u1.type_info = IS_REFERENCE_EX as uint32_t;
            }
            if (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                zend_ref_add_type_source(&raw mut (*(*property).value.ref_0).sources, prop_info);
            }
        }
        let mut _z1_1: *mut zval = &raw mut (*hooked_iter).current_data;
        let mut _z2_1: *const zval = property;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if crate::zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
    }
    if *(&raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\0' as i32
    {
        let mut tmp_0: *const ::core::ffi::c_char =
            zend_get_unmangled_property_name((*prop_info).name);
        let mut __z: *mut zval = &raw mut (*hooked_iter).current_key;
        let mut __s: *mut zend_string =
            zend_string_init(tmp_0, strlen(tmp_0), 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        let mut __z_0: *mut zval = &raw mut (*hooked_iter).current_key;
        let mut __s_0: *mut zend_string = (*prop_info).name;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
    };
}
unsafe extern "C" fn zho_dynamic_it_fetch_current(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    let mut properties: *mut zend_array = (*(*iter).data.value.obj).properties as *mut zend_array;
    let mut pos: HashPosition =
        zend_hash_iterator_pos((*hooked_iter).dynamic_prop_it, properties as *mut HashTable);
    if pos >= (*properties).nNumUsed {
        (*hooked_iter).dynamic_props_done = true_0 != 0;
        return;
    }
    let mut bucket: *mut Bucket = (*properties).c2rust_unnamed.arData.offset(pos as isize);
    if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*bucket).val) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    let mut zobj: *mut zend_object = (*hooked_iter).it.data.value.obj as *mut zend_object;
    if crate::zend_type_core::ptr_is_present((*bucket).key.is_null())
        && zend_check_property_access(zobj, (*bucket).key as *mut zend_string, true_0 != 0)
            as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if crate::zend_type_core::value_is_nonzero((*hooked_iter).by_ref as ::core::ffi::c_int)
        && zval_get_type(&raw mut (*bucket).val) as ::core::ffi::c_int != IS_REFERENCE
    {
        let mut __zv: *mut zval = &raw mut (*bucket).val;
        if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
            let mut _ref: *mut zend_reference = (if 0 != 0 {
                if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
            }) as *mut zend_reference;
            zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
            (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
            let mut _z1: *mut zval = &raw mut (*_ref).val;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
            (*__zv).value.ref_0 = _ref;
            (*__zv).u1.type_info = IS_REFERENCE_EX as uint32_t;
        }
    }
    let mut _z1_0: *mut zval = &raw mut (*hooked_iter).current_data;
    let mut _z2_0: *const zval = &raw mut (*bucket).val;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_0).gc);
    }
    if crate::zend_type_core::ptr_is_present((*bucket).key.is_null()) {
        let mut __z: *mut zval = &raw mut (*hooked_iter).current_key;
        let mut __s: *mut zend_string = (*bucket).key as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        let mut __z_0: *mut zval = &raw mut (*hooked_iter).current_key;
        (*__z_0).value.lval = (*bucket).h as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    };
}
unsafe extern "C" fn zho_it_fetch_current(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    if zval_get_type(&raw mut (*hooked_iter).current_data) as ::core::ffi::c_int != IS_UNDEF {
        return;
    }
    loop {
        if !(*hooked_iter).declared_props_done {
            zho_declared_it_fetch_current(iter);
        } else {
            if (*hooked_iter).dynamic_props_done {
                break;
            }
            zho_dynamic_it_fetch_current(iter);
        }
        if zval_get_type(&raw mut (*hooked_iter).current_data) as ::core::ffi::c_int != IS_UNDEF
            || crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())
        {
            break;
        }
        zho_it_move_forward(iter);
    }
}
unsafe extern "C" fn zho_it_dtor(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zval_ptr_dtor(&raw mut (*iter).data);
    zval_ptr_dtor(&raw mut (*hooked_iter).declared_props);
    zval_ptr_dtor_nogc(&raw mut (*hooked_iter).current_key);
    zval_ptr_dtor(&raw mut (*hooked_iter).current_data);
    zend_hash_iterator_del((*hooked_iter).dynamic_prop_it);
}
unsafe extern "C" fn zho_it_valid(mut iter: *mut zend_object_iterator) -> zend_result {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zho_it_fetch_current(iter);
    return (if zval_get_type(&raw mut (*hooked_iter).current_data) as ::core::ffi::c_int != IS_UNDEF
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn zho_it_get_current_data(mut iter: *mut zend_object_iterator) -> *mut zval {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zho_it_fetch_current(iter);
    return &raw mut (*hooked_iter).current_data;
}
unsafe extern "C" fn zho_it_get_current_key(
    mut iter: *mut zend_object_iterator,
    mut key: *mut zval,
) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zho_it_fetch_current(iter);
    let mut _z1: *mut zval = key;
    let mut _z2: *const zval = &raw mut (*hooked_iter).current_key;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
unsafe extern "C" fn zho_it_move_forward(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zval_ptr_dtor(&raw mut (*hooked_iter).current_data);
    (*hooked_iter).current_data.u1.type_info = IS_UNDEF as uint32_t;
    zval_ptr_dtor_nogc(&raw mut (*hooked_iter).current_key);
    (*hooked_iter).current_key.u1.type_info = IS_UNDEF as uint32_t;
    if !(*hooked_iter).declared_props_done {
        let mut properties: *mut zend_array =
            (*hooked_iter).declared_props.value.arr as *mut zend_array;
        zend_hash_move_forward(properties as *mut HashTable);
        if zend_hash_has_more_elements(properties) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            (*hooked_iter).declared_props_done = true_0 != 0;
        }
    } else if !(*hooked_iter).dynamic_props_done {
        let mut properties_0: *mut zend_array =
            (*(*iter).data.value.obj).properties as *mut zend_array;
        let mut pos: HashPosition = zend_hash_iterator_pos(
            (*hooked_iter).dynamic_prop_it,
            properties_0 as *mut HashTable,
        );
        pos = pos.wrapping_add(1);
        (*executor_globals
            .ht_iterators
            .offset((*hooked_iter).dynamic_prop_it as isize))
        .pos = pos;
    }
}
unsafe extern "C" fn zho_it_rewind(mut iter: *mut zend_object_iterator) {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    zval_ptr_dtor(&raw mut (*hooked_iter).current_data);
    (*hooked_iter).current_data.u1.type_info = IS_UNDEF as uint32_t;
    zval_ptr_dtor_nogc(&raw mut (*hooked_iter).current_key);
    (*hooked_iter).current_key.u1.type_info = IS_UNDEF as uint32_t;
    let mut properties: *mut zend_array =
        (*hooked_iter).declared_props.value.arr as *mut zend_array;
    zend_hash_internal_pointer_reset(properties as *mut HashTable);
    (*hooked_iter).declared_props_done = zend_hash_num_elements(properties) == 0;
    (*hooked_iter).dynamic_props_done = false_0 != 0;
    (*executor_globals
        .ht_iterators
        .offset((*hooked_iter).dynamic_prop_it as isize))
    .pos = (*hooked_iter).dynamic_prop_offset as HashPosition;
}
unsafe extern "C" fn zho_it_get_gc(
    mut iter: *mut zend_object_iterator,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut hooked_iter: *mut zend_hooked_object_iterator =
        iter as *mut zend_hooked_object_iterator;
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*iter).data);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*hooked_iter).declared_props);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*hooked_iter).current_data);
    zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
    return ::core::ptr::null_mut::<HashTable>();
}
static mut zend_hooked_object_it_funcs: zend_object_iterator_funcs = unsafe {
    _zend_object_iterator_funcs {
        dtor: Some(zho_it_dtor as unsafe extern "C" fn(*mut zend_object_iterator) -> ()),
        valid: Some(zho_it_valid as unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result),
        get_current_data: Some(
            zho_it_get_current_data as unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
        ),
        get_current_key: Some(
            zho_it_get_current_key
                as unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
        ),
        move_forward: Some(
            zho_it_move_forward as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        rewind: Some(zho_it_rewind as unsafe extern "C" fn(*mut zend_object_iterator) -> ()),
        invalidate_current: None,
        get_gc: Some(
            zho_it_get_gc
                as unsafe extern "C" fn(
                    *mut zend_object_iterator,
                    *mut *mut zval,
                    *mut ::core::ffi::c_int,
                ) -> *mut HashTable,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn zend_hooked_object_get_iterator(
    mut ce: *mut zend_class_entry,
    mut object: *mut zval,
    mut by_ref: ::core::ffi::c_int,
) -> *mut zend_object_iterator {
    let mut zobj: *mut zend_object = (*object).value.obj as *mut zend_object;
    if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zobj = zend_lazy_object_init(zobj);
        if crate::zend_type_core::ptr_is_absent(zobj.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_object_iterator>();
        }
    }
    let mut iterator: *mut zend_hooked_object_iterator = (if 0 != 0 {
        if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_hooked_object_iterator>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_hooked_object_iterator>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_hooked_object_iterator>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_hooked_object_iterator>() as size_t)
    }) as *mut zend_hooked_object_iterator;
    zend_iterator_init(&raw mut (*iterator).it);
    let mut __z: *mut zval = &raw mut (*iterator).it.data;
    let mut __o: *mut zend_object = zobj;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*iterator).it.funcs = &raw const zend_hooked_object_it_funcs;
    (*iterator).by_ref = crate::zend_type_core::value_is_nonzero(by_ref);
    let mut properties: *mut zend_array =
        zho_build_properties_ex(zobj, true_0 != 0, true_0 != 0, false_0 != 0);
    let mut __arr: *mut zend_array = properties;
    let mut __z_0: *mut zval = &raw mut (*iterator).declared_props;
    (*__z_0).value.arr = __arr as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    (*iterator).declared_props_done = zend_hash_num_elements(properties) == 0;
    zho_dynamic_it_init(iterator);
    (*iterator).current_key.u1.type_info = IS_UNDEF as uint32_t;
    (*iterator).current_data.u1.type_info = IS_UNDEF as uint32_t;
    return &raw mut (*iterator).it;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
