extern "C" {



    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn mkstemp(__template: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn memfd_create(
        __name: *const ::core::ffi::c_char,
        __flags: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn mprotect(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_accel_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_accel_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    static mut accel_globals: zend_accel_globals;
    static zend_alloc_mmap_handlers: zend_shared_memory_handlers;
    static zend_alloc_shm_handlers: zend_shared_memory_handlers;
    static zend_alloc_posix_handlers: zend_shared_memory_handlers;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_discard(ht: *mut HashTable, nNumUsed: uint32_t);
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn fchmod(__fd: ::core::ffi::c_int, __mode: __mode_t) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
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
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
pub type accel_time_t = time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_early_binding {
    pub lcname: *mut zend_string,
    pub rtd_key: *mut zend_string,
    pub lc_parent_name: *mut zend_string,
    pub cache_slot: uint32_t,
}
pub type zend_early_binding = _zend_early_binding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_persistent_script {
    pub script: zend_script,
    pub compiler_halt_offset: zend_long,
    pub ping_auto_globals_mask: ::core::ffi::c_int,
    pub timestamp: accel_time_t,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: uint32_t,
    pub num_early_bindings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub early_bindings: *mut zend_early_binding,
    pub mem: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub dynamic_members: zend_persistent_script_dynamic_members,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_persistent_script_dynamic_members {
    pub last_used: time_t,
    pub hits: zend_ulong,
    pub memory_consumption: ::core::ffi::c_uint,
    pub revalidate: time_t,
}
pub type zend_persistent_script = _zend_persistent_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_directives {
    pub memory_consumption: zend_long,
    pub max_accelerated_files: zend_long,
    pub max_wasted_percentage: ::core::ffi::c_double,
    pub user_blacklist_filename: *mut ::core::ffi::c_char,
    pub force_restart_timeout: zend_long,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: zend_ulong,
    pub file_update_protection: zend_ulong,
    pub error_log: *mut ::core::ffi::c_char,
    pub memory_model: *mut ::core::ffi::c_char,
    pub log_verbosity_level: zend_long,
    pub optimization_level: zend_long,
    pub opt_debug_level: zend_long,
    pub max_file_size: zend_long,
    pub interned_strings_buffer: zend_long,
    pub restrict_api: *mut ::core::ffi::c_char,
    pub lockfile_path: *mut ::core::ffi::c_char,
    pub file_cache: *mut ::core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut ::core::ffi::c_char,
    pub preload_user: *mut ::core::ffi::c_char,
}
pub type zend_accel_directives = _zend_accel_directives;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_globals {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: zend_accel_directives,
    pub cwd: *mut zend_string,
    pub include_path: *mut zend_string,
    pub include_path_key: [::core::ffi::c_char; 32],
    pub cwd_key: [::core::ffi::c_char; 32],
    pub include_path_key_len: ::core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: ::core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: ::core::ffi::c_int,
    pub request_time: time_t,
    pub last_restart_time: time_t,
    pub xlat_table: HashTable,
    pub root_hash: zend_ulong,
    pub preloaded_internal_run_time_cache: *mut ::core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: size_t,
    pub preloading: bool,
    pub mem: *mut ::core::ffi::c_void,
    pub current_persistent_script: *mut zend_persistent_script,
    pub cache_opline: *const zend_op,
    pub cache_persistent_script: *mut zend_persistent_script,
    pub key: *mut zend_string,
    pub pending_ce_cache: *mut HashTable,
}
pub type zend_accel_globals = _zend_accel_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
pub type zend_shared_segment = _zend_shared_segment;
pub type create_segments_t = Option<
    unsafe extern "C" fn(
        size_t,
        *mut *mut *mut zend_shared_segment,
        *mut ::core::ffi::c_int,
        *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type detach_segment_t =
    Option<unsafe extern "C" fn(*mut zend_shared_segment) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_shared_memory_handlers {
    pub create_segments: create_segments_t,
    pub detach_segment: detach_segment_t,
    pub segment_type_size: Option<unsafe extern "C" fn() -> size_t>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _handler_entry {
    pub name: *const ::core::ffi::c_char,
    pub handler: *const zend_shared_memory_handlers,
}
pub type zend_shared_memory_handler_entry = _handler_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_memory_state {
    pub positions: *mut size_t,
    pub shared_free: size_t,
}
pub type zend_shared_memory_state = _zend_shared_memory_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_smm_shared_globals {
    pub shared_segments: *mut *mut zend_shared_segment,
    pub shared_segments_count: ::core::ffi::c_int,
    pub shared_free: size_t,
    pub wasted_shared_memory: size_t,
    pub memory_exhausted: bool,
    pub shared_memory_state: zend_shared_memory_state,
    pub app_shared_globals: *mut ::core::ffi::c_void,
    pub reserved: *mut ::core::ffi::c_void,
    pub reserved_size: size_t,
}
pub type zend_smm_shared_globals = _zend_smm_shared_globals;
pub type align_test = _align_test;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _align_test {
    pub ptr: *mut ::core::ffi::c_void,
    pub dbl: ::core::ffi::c_double,
    pub lng: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flock {
    pub l_type: ::core::ffi::c_short,
    pub l_whence: ::core::ffi::c_short,
    pub l_start: __off_t,
    pub l_len: __off_t,
    pub l_pid: __pid_t,
}
pub const MFD_CLOEXEC: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const ACCEL_LOG_FATAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ACCEL_LOG_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ACCEL_LOG_WARNING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SEM_FILENAME_PREFIX: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b".ZendSem.\0") };
static mut g_shared_alloc_handler: *const zend_shared_memory_handlers =
    ::core::ptr::null::<zend_shared_memory_handlers>();
static mut g_shared_model: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
#[no_mangle]
pub static mut smm_shared_globals: *mut zend_smm_shared_globals =
    ::core::ptr::null::<zend_smm_shared_globals>() as *mut zend_smm_shared_globals;
#[no_mangle]
pub static mut lock_file: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut lockfile_name: [::core::ffi::c_char; 4096] = [0; 4096];
static mut handler_table: [zend_shared_memory_handler_entry; 4] = unsafe {
    [
        _handler_entry {
            name: b"mmap\0" as *const u8 as *const ::core::ffi::c_char,
            handler: &raw const zend_alloc_mmap_handlers,
        },
        _handler_entry {
            name: b"shm\0" as *const u8 as *const ::core::ffi::c_char,
            handler: &raw const zend_alloc_shm_handlers,
        },
        _handler_entry {
            name: b"posix\0" as *const u8 as *const ::core::ffi::c_char,
            handler: &raw const zend_alloc_posix_handlers,
        },
        _handler_entry {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: ::core::ptr::null::<zend_shared_memory_handlers>(),
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_create_lock(
    mut lockfile_path: *mut ::core::ffi::c_char,
) {
    let mut val: ::core::ffi::c_int = 0;
    lock_file = memfd_create(
        b"opcache_lock\0" as *const u8 as *const ::core::ffi::c_char,
        MFD_CLOEXEC,
    );
    if lock_file >= 0 as ::core::ffi::c_int {
        return;
    }
    lock_file = open(
        lockfile_path,
        O_RDWR | O_TMPFILE | O_EXCL | O_CLOEXEC,
        0o666 as ::core::ffi::c_int,
    );
    if lock_file >= 0 as ::core::ffi::c_int {
        return;
    }
    snprintf(
        &raw mut lockfile_name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        b"%s/%sXXXXXX\0" as *const u8 as *const ::core::ffi::c_char,
        lockfile_path,
        SEM_FILENAME_PREFIX.as_ptr(),
    );
    lock_file = mkstemp(&raw mut lockfile_name as *mut ::core::ffi::c_char);
    if lock_file == -(1 as ::core::ffi::c_int) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Unable to create opcache lock file in %s: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            lockfile_path,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
    if fchmod(lock_file, 0o666 as __mode_t) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Unable to change opcache lock file permissions in %s: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            lockfile_path,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
    val = fcntl(lock_file, F_GETFD, 0 as ::core::ffi::c_int);
    val |= FD_CLOEXEC;
    fcntl(lock_file, F_SETFD, val);
    unlink(&raw mut lockfile_name as *mut ::core::ffi::c_char);
}
unsafe extern "C" fn no_memory_bailout(
    mut allocate_size: size_t,
    mut error: *const ::core::ffi::c_char,
) {
    zend_accel_error_noreturn(
        ACCEL_LOG_FATAL,
        b"Unable to allocate shared memory segment of %zu bytes: %s: %s (%d)\0" as *const u8
            as *const ::core::ffi::c_char,
        allocate_size,
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            error
        } else {
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char
        },
        strerror(*__errno_location()),
        *__errno_location(),
    );
}
unsafe extern "C" fn copy_shared_segments(
    mut to: *mut ::core::ffi::c_void,
    mut from: *mut ::core::ffi::c_void,
    mut count: ::core::ffi::c_int,
    mut size: ::core::ffi::c_int,
) {
    let mut shared_segments_v: *mut *mut zend_shared_segment = to as *mut *mut zend_shared_segment;
    let mut shared_segments_to_p: *mut ::core::ffi::c_void = (to as *mut ::core::ffi::c_char)
        .offset(
            (count as usize)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                as isize,
        ) as *mut ::core::ffi::c_void;
    let mut shared_segments_from_p: *mut ::core::ffi::c_void = from;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        let ref mut fresh1 = *shared_segments_v.offset(i as isize);
        *fresh1 = shared_segments_to_p as *mut zend_shared_segment;
        memcpy(shared_segments_to_p, shared_segments_from_p, size as size_t);
        shared_segments_to_p = (shared_segments_to_p as *mut ::core::ffi::c_char)
            .offset(size as isize) as *mut ::core::ffi::c_void;
        shared_segments_from_p = (shared_segments_from_p as *mut ::core::ffi::c_char)
            .offset(size as isize) as *mut ::core::ffi::c_void;
        i += 1;
    }
}
unsafe extern "C" fn zend_shared_alloc_try(
    mut he: *const zend_shared_memory_handler_entry,
    mut requested_size: size_t,
    mut shared_segments_p: *mut *mut *mut zend_shared_segment,
    mut shared_segments_count: *mut ::core::ffi::c_int,
    mut error_in: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    g_shared_alloc_handler = (*he).handler;
    g_shared_model = (*he).name;
    (*smm_shared_globals).shared_segments = ::core::ptr::null_mut::<*mut zend_shared_segment>();
    (*smm_shared_globals).shared_segments_count = 0 as ::core::ffi::c_int;
    res = (*g_shared_alloc_handler)
        .create_segments
        .expect("non-null function pointer")(
        requested_size,
        shared_segments_p,
        shared_segments_count,
        error_in,
    );
    if php_zend_type_core::value_is_nonzero(res) {
        return res;
    }
    if php_zend_type_core::ptr_is_present((*shared_segments_p).is_null()) {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < *shared_segments_count {
            if !(**(*shared_segments_p).offset(i as isize)).p.is_null()
                && (**(*shared_segments_p).offset(i as isize)).p
                    != -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void
            {
                (*g_shared_alloc_handler)
                    .detach_segment
                    .expect("non-null function pointer")(
                    *(*shared_segments_p).offset(i as isize)
                );
            }
            i += 1;
        }
        free(*shared_segments_p as *mut ::core::ffi::c_void);
        *shared_segments_p = ::core::ptr::null_mut::<*mut zend_shared_segment>();
    }
    g_shared_alloc_handler = ::core::ptr::null::<zend_shared_memory_handlers>();
    return ALLOC_FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_startup(
    mut requested_size: size_t,
    mut reserved_size: size_t,
) -> ::core::ffi::c_int {
    let mut tmp_shared_segments: *mut *mut zend_shared_segment =
        ::core::ptr::null_mut::<*mut zend_shared_segment>();
    let mut shared_segments_array_size: size_t = 0;
    let mut tmp_shared_globals: zend_smm_shared_globals = _zend_smm_shared_globals {
        shared_segments: ::core::ptr::null_mut::<*mut zend_shared_segment>(),
        shared_segments_count: 0,
        shared_free: 0,
        wasted_shared_memory: 0,
        memory_exhausted: false,
        shared_memory_state: _zend_shared_memory_state {
            positions: ::core::ptr::null_mut::<size_t>(),
            shared_free: 0,
        },
        app_shared_globals: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved_size: 0,
    };
    let mut p_tmp_shared_globals: *mut zend_smm_shared_globals =
        ::core::ptr::null_mut::<zend_smm_shared_globals>();
    let mut error_in: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut he: *const zend_shared_memory_handler_entry =
        ::core::ptr::null::<zend_shared_memory_handler_entry>();
    let mut res: ::core::ffi::c_int = ALLOC_FAILURE;
    let mut i: ::core::ffi::c_int = 0;
    smm_shared_globals = &raw mut tmp_shared_globals;
    (*smm_shared_globals).shared_free = requested_size.wrapping_sub(reserved_size);
    zend_shared_alloc_create_lock(accel_globals.accel_directives.lockfile_path);
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.memory_model.is_null())
        && *accel_globals
            .accel_directives
            .memory_model
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        let mut model: *const ::core::ffi::c_char = accel_globals.accel_directives.memory_model;
        if strncmp(
            accel_globals.accel_directives.memory_model,
            b"cgi\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            model = b"shm\0" as *const u8 as *const ::core::ffi::c_char;
        }
        he = &raw const handler_table as *const zend_shared_memory_handler_entry;
        while php_zend_type_core::ptr_is_present((*he).name.is_null()) {
            if strcmp(model, (*he).name) == 0 as ::core::ffi::c_int {
                res = zend_shared_alloc_try(
                    he,
                    requested_size,
                    &raw mut (*smm_shared_globals).shared_segments,
                    &raw mut (*smm_shared_globals).shared_segments_count,
                    &raw mut error_in,
                );
                if php_zend_type_core::value_is_nonzero(res) {
                    break;
                }
            }
            he = he.offset(1);
        }
    }
    if res == FAILED_REATTACHED {
        smm_shared_globals = ::core::ptr::null_mut::<zend_smm_shared_globals>();
        return res;
    }
    if php_zend_type_core::ptr_is_absent(g_shared_alloc_handler.is_null()) {
        if (*(&raw const handler_table as *const zend_shared_memory_handler_entry))
            .name
            .is_null()
        {
            smm_shared_globals = ::core::ptr::null_mut::<zend_smm_shared_globals>();
            return NO_SHM_BACKEND;
        }
        he = &raw const handler_table as *const zend_shared_memory_handler_entry;
        while php_zend_type_core::ptr_is_present((*he).name.is_null()) {
            res = zend_shared_alloc_try(
                he,
                requested_size,
                &raw mut (*smm_shared_globals).shared_segments,
                &raw mut (*smm_shared_globals).shared_segments_count,
                &raw mut error_in,
            );
            if php_zend_type_core::value_is_nonzero(res) {
                break;
            }
            he = he.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_absent(g_shared_alloc_handler.is_null()) {
        no_memory_bailout(requested_size, error_in);
        return ALLOC_FAILURE;
    }
    if res == SUCCESSFULLY_REATTACHED {
        return res;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        (**(*smm_shared_globals).shared_segments.offset(i as isize)).end =
            (**(*smm_shared_globals).shared_segments.offset(i as isize)).size;
        i += 1;
    }
    shared_segments_array_size = ((*smm_shared_globals).shared_segments_count as size_t)
        .wrapping_mul((*g_shared_alloc_handler)
            .segment_type_size
            .expect("non-null function pointer")());
    accel_globals.locked = 1 as ::core::ffi::c_int != 0;
    p_tmp_shared_globals =
        zend_shared_alloc(::core::mem::size_of::<zend_smm_shared_globals>() as size_t)
            as *mut zend_smm_shared_globals;
    if php_zend_type_core::ptr_is_absent(p_tmp_shared_globals.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    memset(
        p_tmp_shared_globals as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_smm_shared_globals>() as size_t,
    );
    tmp_shared_segments = zend_shared_alloc(
        shared_segments_array_size.wrapping_add(
            ((*smm_shared_globals).shared_segments_count as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        ),
    ) as *mut *mut zend_shared_segment;
    if php_zend_type_core::ptr_is_absent(tmp_shared_segments.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    copy_shared_segments(
        tmp_shared_segments as *mut ::core::ffi::c_void,
        *(*smm_shared_globals)
            .shared_segments
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*smm_shared_globals).shared_segments_count,
        (*g_shared_alloc_handler)
            .segment_type_size
            .expect("non-null function pointer")() as ::core::ffi::c_int,
    );
    *p_tmp_shared_globals = tmp_shared_globals;
    smm_shared_globals = p_tmp_shared_globals;
    free((*smm_shared_globals).shared_segments as *mut ::core::ffi::c_void);
    (*smm_shared_globals).shared_segments = tmp_shared_segments;
    (*smm_shared_globals).shared_memory_state.positions = zend_shared_alloc(
        (::core::mem::size_of::<size_t>() as size_t)
            .wrapping_mul((*smm_shared_globals).shared_segments_count as size_t),
    ) as *mut size_t;
    if (*smm_shared_globals)
        .shared_memory_state
        .positions
        .is_null()
    {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_nonzero(reserved_size) {
        i = (*smm_shared_globals).shared_segments_count - 1 as ::core::ffi::c_int;
        if (**(*smm_shared_globals).shared_segments.offset(i as isize))
            .size
            .wrapping_sub((**(*smm_shared_globals).shared_segments.offset(i as isize)).pos)
            >= reserved_size
        {
            (**(*smm_shared_globals).shared_segments.offset(i as isize)).end =
                (**(*smm_shared_globals).shared_segments.offset(i as isize))
                    .size
                    .wrapping_sub(reserved_size);
            (*smm_shared_globals).reserved = ((**(*smm_shared_globals)
                .shared_segments
                .offset(i as isize))
            .p as *mut ::core::ffi::c_char)
                .offset((**(*smm_shared_globals).shared_segments.offset(i as isize)).end as isize)
                as *mut ::core::ffi::c_void;
            (*smm_shared_globals).reserved_size = reserved_size;
        } else {
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    accel_globals.locked = 0 as ::core::ffi::c_int != 0;
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_shutdown() {
    let mut tmp_shared_segments: *mut *mut zend_shared_segment =
        ::core::ptr::null_mut::<*mut zend_shared_segment>();
    let mut shared_segments_buf: [*mut zend_shared_segment; 16] =
        [::core::ptr::null_mut::<zend_shared_segment>(); 16];
    let mut shared_segments_array_size: size_t = 0;
    let mut tmp_shared_globals: zend_smm_shared_globals = _zend_smm_shared_globals {
        shared_segments: ::core::ptr::null_mut::<*mut zend_shared_segment>(),
        shared_segments_count: 0,
        shared_free: 0,
        wasted_shared_memory: 0,
        memory_exhausted: false,
        shared_memory_state: _zend_shared_memory_state {
            positions: ::core::ptr::null_mut::<size_t>(),
            shared_free: 0,
        },
        app_shared_globals: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved_size: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    tmp_shared_globals = *smm_shared_globals;
    smm_shared_globals = &raw mut tmp_shared_globals;
    shared_segments_array_size = ((*smm_shared_globals).shared_segments_count as size_t)
        .wrapping_mul(
            (*g_shared_alloc_handler)
                .segment_type_size
                .expect("non-null function pointer")()
            .wrapping_add(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        );
    if shared_segments_array_size > 16 as size_t {
        tmp_shared_segments = malloc(shared_segments_array_size) as *mut *mut zend_shared_segment;
    } else {
        tmp_shared_segments = &raw mut shared_segments_buf as *mut *mut zend_shared_segment;
    }
    copy_shared_segments(
        tmp_shared_segments as *mut ::core::ffi::c_void,
        *(*smm_shared_globals)
            .shared_segments
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (*smm_shared_globals).shared_segments_count,
        (*g_shared_alloc_handler)
            .segment_type_size
            .expect("non-null function pointer")() as ::core::ffi::c_int,
    );
    (*smm_shared_globals).shared_segments = tmp_shared_segments;
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        (*g_shared_alloc_handler)
            .detach_segment
            .expect("non-null function pointer")(
            *(*smm_shared_globals).shared_segments.offset(i as isize),
        );
        i += 1;
    }
    if shared_segments_array_size > 16 as size_t {
        free((*smm_shared_globals).shared_segments as *mut ::core::ffi::c_void);
    }
    (*smm_shared_globals).shared_segments = ::core::ptr::null_mut::<*mut zend_shared_segment>();
    g_shared_alloc_handler = ::core::ptr::null::<zend_shared_memory_handlers>();
    close(lock_file);
}
unsafe extern "C" fn zend_shared_alloc_get_largest_free_block() -> size_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut largest_block_size: size_t = 0 as size_t;
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        let mut block_size: size_t = (**(*smm_shared_globals).shared_segments.offset(i as isize))
            .end
            .wrapping_sub((**(*smm_shared_globals).shared_segments.offset(i as isize)).pos);
        if block_size > largest_block_size {
            largest_block_size = block_size;
        }
        i += 1;
    }
    return largest_block_size;
}
pub const MIN_FREE_MEMORY: ::core::ffi::c_int =
    64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut i: ::core::ffi::c_int = 0;
    let mut block_size: size_t = size.wrapping_add(
        (if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t),
    ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
        8 as size_t
    } else {
        ::core::mem::align_of::<align_test>()
    })
    .wrapping_sub(1 as size_t);
    if !accel_globals.locked {
        zend_accel_error_noreturn(
            ACCEL_LOG_ERROR,
            b"Shared memory lock not obtained\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if block_size > (*smm_shared_globals).shared_free {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Not enough free shared space to allocate %zu bytes (%zu bytes free)\0" as *const u8
                as *const ::core::ffi::c_char,
            size,
            (*smm_shared_globals).shared_free,
        );
        if zend_shared_alloc_get_largest_free_block() < MIN_FREE_MEMORY as size_t {
            (*smm_shared_globals).memory_exhausted = 1 as ::core::ffi::c_int != 0;
        }
        return NULL_0;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        if (**(*smm_shared_globals).shared_segments.offset(i as isize))
            .end
            .wrapping_sub((**(*smm_shared_globals).shared_segments.offset(i as isize)).pos)
            >= block_size
        {
            let mut retval: *mut ::core::ffi::c_void = ((**(*smm_shared_globals)
                .shared_segments
                .offset(i as isize))
            .p as *mut ::core::ffi::c_char)
                .offset((**(*smm_shared_globals).shared_segments.offset(i as isize)).pos as isize)
                as *mut ::core::ffi::c_void;
            let ref mut fresh0 = (**(*smm_shared_globals).shared_segments.offset(i as isize)).pos;
            *fresh0 = (*fresh0).wrapping_add(block_size);
            (*smm_shared_globals).shared_free =
                (*smm_shared_globals).shared_free.wrapping_sub(block_size);
            return retval;
        }
        i += 1;
    }
    zend_accel_error(
        ACCEL_LOG_WARNING,
        b"Not enough free shared space to allocate %zu bytes (%zu bytes free)\0" as *const u8
            as *const ::core::ffi::c_char,
        size,
        (*smm_shared_globals).shared_free,
    );
    if zend_shared_alloc_get_largest_free_block() < MIN_FREE_MEMORY as size_t {
        (*smm_shared_globals).memory_exhausted = 1 as ::core::ffi::c_int != 0;
    }
    return NULL_0;
}
#[inline(always)]
unsafe extern "C" fn zend_rotr3(mut key: zend_ulong) -> zend_ulong {
    return key >> 3 as ::core::ffi::c_int
        | key
            << (::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(3 as usize);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_size(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> ::core::ffi::c_int {
    let mut old_p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut key: zend_ulong = source as zend_ulong;
    key = zend_rotr3(key);
    old_p = zend_hash_index_find_ptr(&raw mut accel_globals.xlat_table, key);
    if php_zend_type_core::ptr_is_present(old_p.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    zend_hash_index_add_new_ptr(&raw mut accel_globals.xlat_table, key, source);
    return (size.wrapping_add(
        (if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t),
    ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
        8 as size_t
    } else {
        ::core::mem::align_of::<align_test>()
    })
    .wrapping_sub(1 as size_t)) as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn _zend_shared_memdup(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut get_xlat: bool,
    mut set_xlat: bool,
    mut free_source: bool,
) -> *mut ::core::ffi::c_void {
    let mut old_p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut retval: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut key: zend_ulong = 0;
    if get_xlat {
        key = source as zend_ulong;
        key = zend_rotr3(key);
        old_p = zend_hash_index_find_ptr(&raw mut accel_globals.xlat_table, key);
        if php_zend_type_core::ptr_is_present(old_p.is_null()) {
            return old_p;
        }
    }
    retval = accel_globals.mem;
    accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char).offset(
        (size.wrapping_add(
            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as size_t
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as size_t),
        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t)) as isize,
    ) as *mut ::core::ffi::c_void;
    memcpy(retval, source, size);
    if set_xlat {
        if !get_xlat {
            key = source as zend_ulong;
            key = zend_rotr3(key);
        }
        zend_hash_index_add_new_ptr(&raw mut accel_globals.xlat_table, key, retval);
    }
    if free_source {
        _efree(source);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_get_put_free(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, true_0 != 0, true_0 != 0, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_put_free(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, false_0 != 0, true_0 != 0, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_free(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, false_0 != 0, false_0 != 0, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_get_put(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, true_0 != 0, true_0 != 0, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup_put(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, false_0 != 0, true_0 != 0, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_memdup(
    mut source: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_shared_memdup(source, size, false_0 != 0, false_0 != 0, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_safe_unlock() {
    if accel_globals.locked {
        zend_shared_alloc_unlock();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_lock() {
    let mut mem_write_lock: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    mem_write_lock.l_type = F_WRLCK as ::core::ffi::c_short;
    mem_write_lock.l_whence = SEEK_SET as ::core::ffi::c_short;
    mem_write_lock.l_start = 0 as __off_t;
    mem_write_lock.l_len = 1 as __off_t;
    while fcntl(lock_file, F_SETLKW, &raw mut mem_write_lock) == -(1 as ::core::ffi::c_int) {
        if *__errno_location() == EINTR {
            continue;
        }
        zend_accel_error_noreturn(
            ACCEL_LOG_ERROR,
            b"Cannot create lock - %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
    accel_globals.locked = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_unlock() {
    let mut mem_write_unlock: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    mem_write_unlock.l_type = F_UNLCK as ::core::ffi::c_short;
    mem_write_unlock.l_whence = SEEK_SET as ::core::ffi::c_short;
    mem_write_unlock.l_start = 0 as __off_t;
    mem_write_unlock.l_len = 1 as __off_t;
    accel_globals.locked = 0 as ::core::ffi::c_int != 0;
    if fcntl(lock_file, F_SETLK, &raw mut mem_write_unlock) == -(1 as ::core::ffi::c_int) {
        zend_accel_error_noreturn(
            ACCEL_LOG_ERROR,
            b"Cannot remove lock - %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_init_xlat_table() {
    _zend_hash_init(
        &raw mut accel_globals.xlat_table,
        128 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_destroy_xlat_table() {
    zend_hash_destroy(&raw mut accel_globals.xlat_table);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_clear_xlat_table() {
    zend_hash_clean(&raw mut accel_globals.xlat_table);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_checkpoint_xlat_table() -> uint32_t {
    return accel_globals.xlat_table.nNumUsed;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_restore_xlat_table(mut checkpoint: uint32_t) {
    zend_hash_discard(&raw mut accel_globals.xlat_table, checkpoint);
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_register_xlat_entry(
    mut key_pointer: *const ::core::ffi::c_void,
    mut value: *const ::core::ffi::c_void,
) {
    let mut key: zend_ulong = key_pointer as zend_ulong;
    key = zend_rotr3(key);
    zend_hash_index_add_new_ptr(
        &raw mut accel_globals.xlat_table,
        key,
        value as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_get_xlat_entry(
    mut key_pointer: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut retval: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut key: zend_ulong = key_pointer as zend_ulong;
    key = zend_rotr3(key);
    retval = zend_hash_index_find_ptr(&raw mut accel_globals.xlat_table, key);
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        return NULL_0;
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_get_free_memory() -> size_t {
    return (*smm_shared_globals).shared_free;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_save_state() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        *(*smm_shared_globals)
            .shared_memory_state
            .positions
            .offset(i as isize) = (**(*smm_shared_globals).shared_segments.offset(i as isize)).pos;
        i += 1;
    }
    (*smm_shared_globals).shared_memory_state.shared_free = (*smm_shared_globals).shared_free;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shared_alloc_restore_state() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        (**(*smm_shared_globals).shared_segments.offset(i as isize)).pos = *(*smm_shared_globals)
            .shared_memory_state
            .positions
            .offset(i as isize);
        i += 1;
    }
    (*smm_shared_globals).shared_free = (*smm_shared_globals).shared_memory_state.shared_free;
    (*smm_shared_globals).memory_exhausted = 0 as ::core::ffi::c_int != 0;
    (*smm_shared_globals).wasted_shared_memory = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_get_shared_model() -> *const ::core::ffi::c_char {
    return g_shared_model;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_shared_protect(mut protected: bool) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(smm_shared_globals.is_null()) {
        return;
    }
    let mode: ::core::ffi::c_int = if php_zend_type_core::value_is_nonzero(protected as ::core::ffi::c_int) {
        PROT_READ
    } else {
        PROT_READ | PROT_WRITE
    };
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        mprotect(
            (**(*smm_shared_globals).shared_segments.offset(i as isize)).p,
            (**(*smm_shared_globals).shared_segments.offset(i as isize)).end,
            mode,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_in_shm(mut ptr: *mut ::core::ffi::c_void) -> bool {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(smm_shared_globals.is_null()) {
        return false_0 != 0;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*smm_shared_globals).shared_segments_count {
        if ptr as *mut ::core::ffi::c_char
            >= (**(*smm_shared_globals).shared_segments.offset(i as isize)).p
                as *mut ::core::ffi::c_char
            && (ptr as *mut ::core::ffi::c_char)
                < ((**(*smm_shared_globals).shared_segments.offset(i as isize)).p
                    as *mut ::core::ffi::c_char)
                    .offset(
                        (**(*smm_shared_globals).shared_segments.offset(i as isize)).end as isize,
                    )
        {
            return true_0 != 0;
        }
        i += 1;
    }
    return false_0 != 0;
}
pub const ALLOC_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FAILED_REATTACHED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SUCCESSFULLY_REATTACHED: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NO_SHM_BACKEND: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const F_SETLK64: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const F_SETLKW64: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const O_EXCL: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const __O_DIRECTORY: ::core::ffi::c_int = 0o200000 as ::core::ffi::c_int;
pub const __O_CLOEXEC: ::core::ffi::c_int = 0o2000000 as ::core::ffi::c_int;
pub const __O_TMPFILE: ::core::ffi::c_int = 0o20000000 as ::core::ffi::c_int | __O_DIRECTORY;
pub const F_SETLK: ::core::ffi::c_int = F_SETLK64;
pub const F_SETLKW: ::core::ffi::c_int = F_SETLKW64;
pub const O_CLOEXEC: ::core::ffi::c_int = __O_CLOEXEC;
pub const O_TMPFILE: ::core::ffi::c_int = __O_TMPFILE;
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_WRLCK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_UNLCK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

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
