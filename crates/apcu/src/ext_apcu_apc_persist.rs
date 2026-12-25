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
extern "C" {
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn php_apc_serializer(
        buf: *mut *mut ::core::ffi::c_uchar,
        buf_len: *mut size_t,
        value: *const zval,
        config: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn php_apc_unserializer(
        value: *mut zval,
        buf: *mut ::core::ffi::c_uchar,
        buf_len: size_t,
        config: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn apc_sma_malloc(
        sma: *mut apc_sma_t,
        size: size_t,
        init_callback: apc_sma_malloc_init_f,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type zend_bool = bool;
pub type apc_serialize_t = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const zval,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type apc_unserialize_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut ::core::ffi::c_uchar,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_serializer_t {
    pub name: *const ::core::ffi::c_char,
    pub serialize: apc_serialize_t,
    pub unserialize: apc_unserialize_t,
    pub config: *mut ::core::ffi::c_void,
}
pub type apc_sma_expunge_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> zend_bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _apc_sma_t {
    pub initialized: zend_bool,
    pub expunge: apc_sma_expunge_f,
    pub data: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub max_alloc_size: size_t,
    pub shmaddr: *mut ::core::ffi::c_void,
}
pub type apc_sma_t = _apc_sma_t;
pub type apc_sma_malloc_init_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_cache_entry_t {
    pub next: uintptr_t,
    pub prev: uintptr_t,
    pub ttl: zend_long,
    pub ref_count: zend_long,
    pub nhits: zend_long,
    pub ctime: time_t,
    pub mtime: time_t,
    pub dtime: time_t,
    pub atime: time_t,
    pub mem_size: zend_long,
    pub val: zval,
    pub key: zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _apc_persist_context_t {
    pub serializer: *mut apc_serializer_t,
    pub size: size_t,
    pub memoization_needed: zend_bool,
    pub use_serialization: zend_bool,
    pub serialized_str: *mut ::core::ffi::c_uchar,
    pub serialized_str_len: size_t,
    pub alloc: *mut ::core::ffi::c_char,
    pub alloc_cur: *mut ::core::ffi::c_char,
    pub already_counted: HashTable,
    pub already_allocated: HashTable,
}
pub type apc_persist_context_t = _apc_persist_context_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _apc_unpersist_context_t {
    pub memoization_needed: zend_bool,
    pub already_copied: HashTable,
    pub alloc: *mut ::core::ffi::c_char,
}
pub type apc_unpersist_context_t = _apc_unpersist_context_t;
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_MASK: uint32_t = -(2 as ::core::ffi::c_int) as uint32_t;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const GC_ARRAY: ::core::ffi::c_int = IS_ARRAY;
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) { (*s).h } else { zend_string_hash_func(s) };
}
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
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        )
    };
}
#[inline]
unsafe extern "C" fn apc_persist_compute_offset(
    mut ptr: *mut ::core::ffi::c_void,
    mut ctxt: *mut apc_persist_context_t,
) -> *mut ::core::ffi::c_void {
    '_c2rust_label: {
        if ptr as uintptr_t >= (*ctxt).alloc as uintptr_t
            && (ptr as uintptr_t)
                < ((*ctxt).alloc as uintptr_t).wrapping_add((*ctxt).size as uintptr_t)
        {} else {
            __assert_fail(
                b"((uintptr_t)ptr >= (uintptr_t)ctxt->alloc) && ((uintptr_t)ptr < ((uintptr_t)ctxt->alloc + (uintptr_t)ctxt->size))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_persist.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                82 as ::core::ffi::c_uint,
                b"void *apc_persist_compute_offset(void *, apc_persist_context_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (ptr as uintptr_t).wrapping_sub((*ctxt).alloc as uintptr_t)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn apc_shr3(mut index: zend_ulong) -> zend_ulong {
    return index >> 3 as ::core::ffi::c_int
        | index << SIZEOF_ZEND_LONG * 8 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn apc_persist_copy_zval(
    mut ctxt: *mut apc_persist_context_t,
    mut zv: *mut zval,
) {
    if (zval_get_type(zv) as ::core::ffi::c_int) < IS_STRING {
        return;
    }
    apc_persist_copy_zval_impl(ctxt, zv);
    (*zv).value.ptr = apc_persist_compute_offset((*zv).value.ptr, ctxt);
}
unsafe extern "C" fn apc_persist_init_context(
    mut ctxt: *mut apc_persist_context_t,
    mut serializer: *mut apc_serializer_t,
) {
    (*ctxt).serializer = serializer;
    (*ctxt).size = 0 as size_t;
    (*ctxt).memoization_needed = 0 as ::core::ffi::c_int != 0;
    (*ctxt).use_serialization = 0 as ::core::ffi::c_int != 0;
    (*ctxt).serialized_str = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*ctxt).serialized_str_len = 0 as size_t;
    (*ctxt).alloc = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*ctxt).alloc_cur = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn apc_persist_destroy_context(mut ctxt: *mut apc_persist_context_t) {
    if (*ctxt).memoization_needed {
        zend_hash_destroy(&raw mut (*ctxt).already_counted);
        zend_hash_destroy(&raw mut (*ctxt).already_allocated);
    }
    if php_zend_type_core::ptr_is_present((*ctxt).serialized_str.is_null()) {
        _efree((*ctxt).serialized_str as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn apc_persist_calc_memoize(
    mut ctxt: *mut apc_persist_context_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> zend_bool {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: zend_ulong = 0;
    if !(*ctxt).memoization_needed {
        return 0 as ::core::ffi::c_int != 0;
    }
    key = apc_shr3(ptr as uintptr_t as zend_ulong);
    if zend_hash_index_exists(&raw mut (*ctxt).already_counted, key) {
        return 1 as ::core::ffi::c_int != 0;
    }
    tmp.u1.type_info = IS_NULL as uint32_t;
    zend_hash_index_add_new(&raw mut (*ctxt).already_counted, key, &raw mut tmp);
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn apc_persist_calc_ht(
    mut ctxt: *mut apc_persist_context_t,
    mut ht: *const HashTable,
) -> zend_bool {
    let mut idx: uint32_t = 0;
    if php_zend_type_core::value_is_zero((*ht).nNumOfElements) {
        return 1 as ::core::ffi::c_int != 0;
    }
    (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
        .wrapping_add(
            ((::core::mem::size_of::<HashTable>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK)
                as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
            .wrapping_add(
                (((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*ht).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                    )
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                    as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut val: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(idx as isize);
            if !apc_persist_calc_zval(ctxt, val) {
                return 0 as ::core::ffi::c_int != 0;
            }
            idx = idx.wrapping_add(1);
        }
    } else {
        (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
            .wrapping_add(
                (((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_add(
                        ((*ht).nNumUsed as size_t)
                            .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                    )
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                    as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_UNDEF) {
                if zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_INDIRECT
                {
                    (*ctxt).use_serialization = 1 as ::core::ffi::c_int != 0;
                    return 0 as ::core::ffi::c_int != 0;
                }
                if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                    (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((24 as size_t)
                                .wrapping_add((*(*p).key).len)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(ZEND_MM_ALIGNMENT)
                                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                                as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
                }
                if !apc_persist_calc_zval(ctxt, &raw mut (*p).val) {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            idx = idx.wrapping_add(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn apc_persist_calc_serialize(
    mut ctxt: *mut apc_persist_context_t,
    mut zv: *const zval,
) -> zend_bool {
    let mut buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut buf_len: size_t = 0 as size_t;
    let mut serialize: apc_serialize_t = Some(
        php_apc_serializer
            as unsafe extern "C" fn(
                *mut *mut ::core::ffi::c_uchar,
                *mut size_t,
                *const zval,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    );
    let mut config: *mut ::core::ffi::c_void = NULL_0;
    if php_zend_type_core::ptr_is_present((*ctxt).serializer.is_null()) {
        serialize = (*(*ctxt).serializer).serialize;
        config = (*(*ctxt).serializer).config;
    }
    if serialize
        .expect("non-null function pointer")(&raw mut buf, &raw mut buf_len, zv, config)
        == 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    (*ctxt).serialized_str = buf;
    (*ctxt).serialized_str_len = buf_len;
    (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
        .wrapping_add(
            ((24 as size_t)
                .wrapping_add(buf_len)
                .wrapping_add(1 as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn apc_persist_calc_zval(
    mut ctxt: *mut apc_persist_context_t,
    mut zv: *const zval,
) -> zend_bool {
    if (zval_get_type(zv) as ::core::ffi::c_int) < IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*ctxt).use_serialization {
        return apc_persist_calc_serialize(ctxt, zv);
    }
    if apc_persist_calc_memoize(ctxt, (*zv).value.counted as *mut ::core::ffi::c_void) {
        return 1 as ::core::ffi::c_int != 0;
    }
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING => {
            (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
                .wrapping_add(
                    ((24 as size_t)
                        .wrapping_add((*(*zv).value.str_0).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                        as ::core::ffi::c_ulong,
                ) as size_t as size_t;
            return 1 as ::core::ffi::c_int != 0;
        }
        IS_ARRAY => return apc_persist_calc_ht(ctxt, (*zv).value.arr),
        IS_REFERENCE => {
            (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
                .wrapping_add(
                    ((::core::mem::size_of::<zend_reference>() as usize)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK)
                        as ::core::ffi::c_ulong,
                ) as size_t as size_t;
            return apc_persist_calc_zval(ctxt, &raw mut (*(*zv).value.ref_0).val);
        }
        IS_OBJECT => {
            (*ctxt).use_serialization = 1 as ::core::ffi::c_int != 0;
            return 0 as ::core::ffi::c_int != 0;
        }
        IS_RESOURCE => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot store resources in apcu cache\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int != 0;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn apc_persist_calc(
    mut ctxt: *mut apc_persist_context_t,
    mut key: *const zend_string,
    mut zv: *const zval,
) -> zend_bool {
    (*ctxt).size = ((*ctxt).size as ::core::ffi::c_ulong)
        .wrapping_add(
            (((120 as size_t)
                .wrapping_add((*key).len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    return apc_persist_calc_zval(ctxt, zv);
}
#[inline]
unsafe extern "C" fn apc_persist_get_already_allocated(
    mut ctxt: *mut apc_persist_context_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if (*ctxt).memoization_needed {
        return zend_hash_index_find_ptr(
            &raw mut (*ctxt).already_allocated,
            ptr as zend_ulong,
        );
    }
    return NULL_0;
}
#[inline]
unsafe extern "C" fn apc_persist_add_already_allocated(
    mut ctxt: *mut apc_persist_context_t,
    mut old_ptr: *const ::core::ffi::c_void,
    mut new_ptr: *mut ::core::ffi::c_void,
) {
    if (*ctxt).memoization_needed {
        zend_hash_index_add_new_ptr(
            &raw mut (*ctxt).already_allocated,
            old_ptr as zend_ulong,
            new_ptr,
        );
    }
}
#[inline]
unsafe extern "C" fn apc_persist_alloc(
    mut ctxt: *mut apc_persist_context_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = (*ctxt).alloc_cur
        as *mut ::core::ffi::c_void;
    (*ctxt).alloc_cur = (*ctxt)
        .alloc_cur
        .offset(
            (size.wrapping_add(ZEND_MM_ALIGNMENT).wrapping_sub(1 as size_t)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
    return ptr;
}
#[inline]
unsafe extern "C" fn apc_persist_alloc_copy(
    mut ctxt: *mut apc_persist_context_t,
    mut val: *const ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = apc_persist_alloc(ctxt, size);
    memcpy(ptr, val, size);
    return ptr;
}
unsafe extern "C" fn apc_persist_copy_cstr(
    mut ctxt: *mut apc_persist_context_t,
    mut orig_buf: *const ::core::ffi::c_char,
    mut buf_len: size_t,
    mut hash: zend_ulong,
) -> *mut zend_string {
    let mut str: *mut zend_string = apc_persist_alloc(
        ctxt,
        (24 as size_t).wrapping_add(buf_len).wrapping_add(1 as size_t),
    ) as *mut zend_string;
    zend_gc_set_refcount(&raw mut (*str).gc, 1 as uint32_t);
    (*str).gc.u.type_info = (6 as ::core::ffi::c_int | GC_PERSISTENT << GC_FLAGS_SHIFT)
        as uint32_t;
    (*str).h = hash;
    (*str).len = buf_len;
    memcpy(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        orig_buf as *const ::core::ffi::c_void,
        buf_len,
    );
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(buf_len as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    return str;
}
unsafe extern "C" fn apc_persist_copy_zstr_no_add(
    mut ctxt: *mut apc_persist_context_t,
    mut orig_str: *mut zend_string,
) -> *mut zend_string {
    return apc_persist_copy_cstr(
        ctxt,
        &raw mut (*orig_str).val as *mut ::core::ffi::c_char,
        (*orig_str).len,
        zend_string_hash_val(orig_str as *mut zend_string),
    );
}
#[inline]
unsafe extern "C" fn apc_persist_copy_zstr(
    mut ctxt: *mut apc_persist_context_t,
    mut orig_str: *mut zend_string,
) -> *mut zend_string {
    let mut str: *mut zend_string = apc_persist_copy_zstr_no_add(ctxt, orig_str);
    apc_persist_add_already_allocated(
        ctxt,
        orig_str as *const ::core::ffi::c_void,
        str as *mut ::core::ffi::c_void,
    );
    return str;
}
unsafe extern "C" fn apc_persist_copy_ref(
    mut ctxt: *mut apc_persist_context_t,
    mut orig_ref: *const zend_reference,
) -> *mut zend_reference {
    let mut ref_0: *mut zend_reference = apc_persist_alloc(
        ctxt,
        ::core::mem::size_of::<zend_reference>() as size_t,
    ) as *mut zend_reference;
    apc_persist_add_already_allocated(
        ctxt,
        orig_ref as *const ::core::ffi::c_void,
        ref_0 as *mut ::core::ffi::c_void,
    );
    zend_gc_set_refcount(&raw mut (*ref_0).gc, 1 as uint32_t);
    (*ref_0).gc.u.type_info = (10 as ::core::ffi::c_int
        | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
            << 0 as ::core::ffi::c_int | GC_PERSISTENT << GC_FLAGS_SHIFT) as uint32_t;
    (*ref_0).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    let mut _z1: *mut zval = &raw mut (*ref_0).val;
    let mut _z2: *const zval = &raw const (*orig_ref).val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    apc_persist_copy_zval(ctxt, &raw mut (*ref_0).val);
    return ref_0;
}
static mut uninitialized_bucket: [uint32_t; 2] = [HT_INVALID_IDX, HT_INVALID_IDX];
unsafe extern "C" fn apc_persist_copy_ht(
    mut ctxt: *mut apc_persist_context_t,
    mut orig_ht: *const HashTable,
) -> *mut zend_array {
    if php_zend_type_core::value_is_zero((*orig_ht).nNumOfElements) {
        return (*ctxt).alloc as *mut zend_array;
    }
    let mut ht: *mut HashTable = apc_persist_alloc_copy(
        ctxt,
        orig_ht as *const ::core::ffi::c_void,
        ::core::mem::size_of::<HashTable>() as size_t,
    ) as *mut HashTable;
    let mut idx: uint32_t = 0;
    apc_persist_add_already_allocated(
        ctxt,
        orig_ht as *const ::core::ffi::c_void,
        ht as *mut ::core::ffi::c_void,
    );
    zend_gc_set_refcount(&raw mut (*ht).gc, 1 as uint32_t);
    (*ht).gc.u.type_info = (7 as ::core::ffi::c_int | GC_PERSISTENT << GC_FLAGS_SHIFT)
        as uint32_t;
    (*ht).pDestructor = Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ())
        as dtor_func_t;
    (*ht).u.flags |= HASH_FLAG_STATIC_KEYS as uint32_t;
    if php_zend_type_core::value_is_zero((*ht).nNumUsed) {
        (*ht).u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
        (*ht).nNextFreeElement = 0 as zend_long;
        (*ht).nTableMask = HT_MIN_MASK;
        (*ht).c2rust_unnamed.arData = (&raw const uninitialized_bucket
            as *mut ::core::ffi::c_char)
            .offset(
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *mut Bucket;
        return ht as *mut zend_array;
    }
    (*ht).nNextFreeElement = 0 as zend_long;
    (*ht).nInternalPointer = HT_INVALID_IDX;
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        (*ht).c2rust_unnamed.arData = (apc_persist_alloc_copy(
            ctxt,
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                .offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *const ::core::ffi::c_void,
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
                ),
        ) as *mut ::core::ffi::c_char)
            .offset(
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *mut Bucket;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut val: *mut zval = (*ht).c2rust_unnamed.arPacked.offset(idx as isize);
            if !(zval_get_type(val) as ::core::ffi::c_int == IS_UNDEF) {
                if (*ht).nInternalPointer == HT_INVALID_IDX {
                    (*ht).nInternalPointer = idx;
                }
                if idx as zend_long >= (*ht).nNextFreeElement {
                    (*ht).nNextFreeElement = idx.wrapping_add(1 as uint32_t)
                        as zend_long;
                }
                apc_persist_copy_zval(ctxt, val);
            }
            idx = idx.wrapping_add(1);
        }
        (*ht).c2rust_unnamed.arPacked = apc_persist_compute_offset(
            (*ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_void,
            ctxt,
        ) as *mut zval;
    } else {
        (*ht).c2rust_unnamed.arData = (apc_persist_alloc_copy(
            ctxt,
            ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                .offset(
                    -(((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *const ::core::ffi::c_void,
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ht).nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                ),
        ) as *mut ::core::ffi::c_char)
            .offset(
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *mut Bucket;
        idx = 0 as uint32_t;
        while idx < (*ht).nNumUsed {
            let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
            if !(zval_get_type(&raw mut (*p).val) as ::core::ffi::c_int == IS_UNDEF) {
                if (*ht).nInternalPointer == HT_INVALID_IDX {
                    (*ht).nInternalPointer = idx;
                }
                if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                    (*p).key = apc_persist_copy_zstr_no_add(
                        ctxt,
                        (*p).key as *mut zend_string,
                    ) as *mut zend_string;
                    (*p).key = apc_persist_compute_offset(
                        (*p).key as *mut ::core::ffi::c_void,
                        ctxt,
                    ) as *mut zend_string;
                    (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
                } else if (*p).h as zend_long >= (*ht).nNextFreeElement {
                    (*ht).nNextFreeElement = (*p).h.wrapping_add(1 as zend_ulong)
                        as zend_long;
                }
                apc_persist_copy_zval(ctxt, &raw mut (*p).val);
            }
            idx = idx.wrapping_add(1);
        }
        (*ht).c2rust_unnamed.arData = apc_persist_compute_offset(
            (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            ctxt,
        ) as *mut Bucket;
    }
    return ht as *mut zend_array;
}
unsafe extern "C" fn apc_persist_copy_serialize(
    mut ctxt: *mut apc_persist_context_t,
    mut zv: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut orig_type: zend_uchar = zval_get_type(zv) as zend_uchar;
    str = apc_persist_copy_cstr(
        ctxt,
        (*ctxt).serialized_str as *mut ::core::ffi::c_char,
        (*ctxt).serialized_str_len,
        0 as zend_ulong,
    );
    (*zv).value.ptr = str as *mut ::core::ffi::c_void;
    (*zv).u1.type_info = IS_PTR as uint32_t;
}
unsafe extern "C" fn apc_persist_copy_zval_impl(
    mut ctxt: *mut apc_persist_context_t,
    mut zv: *mut zval,
) {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*ctxt).use_serialization {
        apc_persist_copy_serialize(ctxt, zv);
        return;
    }
    ptr = apc_persist_get_already_allocated(
        ctxt,
        (*zv).value.counted as *mut ::core::ffi::c_void,
    );
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING => {
            if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                ptr = apc_persist_copy_zstr(ctxt, (*zv).value.str_0 as *mut zend_string)
                    as *mut ::core::ffi::c_void;
            }
            let mut __z: *mut zval = zv;
            let mut __s: *mut zend_string = ptr as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            return;
        }
        IS_ARRAY => {
            if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                ptr = apc_persist_copy_ht(ctxt, (*zv).value.arr)
                    as *mut ::core::ffi::c_void;
            }
            let mut __arr: *mut zend_array = ptr as *mut zend_array;
            let mut __z_0: *mut zval = zv;
            (*__z_0).value.arr = __arr as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            return;
        }
        IS_REFERENCE => {
            if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                ptr = apc_persist_copy_ref(ctxt, (*zv).value.ref_0)
                    as *mut ::core::ffi::c_void;
            }
            let mut __z_1: *mut zval = zv;
            (*__z_1).value.ref_0 = ptr as *mut zend_reference;
            (*__z_1).u1.type_info = IS_REFERENCE_EX as uint32_t;
            return;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn apc_persist_create_entry(
    mut ctxt: *mut apc_persist_context_t,
    mut key: *mut zend_string,
    mut zv: *const zval,
) -> *mut apc_cache_entry_t {
    let mut entry: *mut apc_cache_entry_t = apc_persist_alloc(
        ctxt,
        (120 as size_t)
            .wrapping_add((*key).len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
    ) as *mut apc_cache_entry_t;
    zend_gc_set_refcount(&raw mut (*entry).key.gc, 1 as uint32_t);
    (*entry).key.gc.u.type_info = (6 as ::core::ffi::c_int
        | GC_PERSISTENT << GC_FLAGS_SHIFT) as uint32_t;
    (*entry).key.len = (*key).len;
    memcpy(
        &raw mut (*entry).key.val as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        &raw mut (*key).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*key).len,
    );
    *(&raw mut (*entry).key.val as *mut ::core::ffi::c_char)
        .offset((*key).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*entry).key.h = zend_string_hash_val(key as *mut zend_string);
    let mut _z1: *mut zval = &raw mut (*entry).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    apc_persist_copy_zval(ctxt, &raw mut (*entry).val);
    return entry;
}
unsafe extern "C" fn apc_persist_sma_init_entry(mut entry: *mut apc_cache_entry_t) {
    (*entry).ref_count = 1 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn apc_persist(
    mut sma: *mut apc_sma_t,
    mut serializer: *mut apc_serializer_t,
    mut key: *mut zend_string,
    mut val: *const zval,
) -> *mut apc_cache_entry_t {
    let mut ctxt: apc_persist_context_t = _apc_persist_context_t {
        serializer: ::core::ptr::null_mut::<apc_serializer_t>(),
        size: 0,
        memoization_needed: false,
        use_serialization: false,
        serialized_str: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        serialized_str_len: 0,
        alloc: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        alloc_cur: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        already_counted: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        already_allocated: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
    };
    let mut entry: *mut apc_cache_entry_t = ::core::ptr::null_mut::<apc_cache_entry_t>();
    apc_persist_init_context(&raw mut ctxt, serializer);
    if php_zend_type_core::ptr_is_absent(serializer.is_null()) && zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
        ctxt.memoization_needed = 1 as ::core::ffi::c_int != 0;
        _zend_hash_init(
            &raw mut ctxt.already_counted,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        _zend_hash_init(
            &raw mut ctxt.already_allocated,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_OBJECT
        || php_zend_type_core::ptr_is_present(serializer.is_null()) && zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY
    {
        ctxt.use_serialization = 1 as ::core::ffi::c_int != 0;
    }
    if !apc_persist_calc(&raw mut ctxt, key, val) {
        if !ctxt.use_serialization {
            apc_persist_destroy_context(&raw mut ctxt);
            return ::core::ptr::null_mut::<apc_cache_entry_t>();
        }
        apc_persist_destroy_context(&raw mut ctxt);
        apc_persist_init_context(&raw mut ctxt, serializer);
        ctxt.use_serialization = 1 as ::core::ffi::c_int != 0;
        if !apc_persist_calc(&raw mut ctxt, key, val) {
            apc_persist_destroy_context(&raw mut ctxt);
            return ::core::ptr::null_mut::<apc_cache_entry_t>();
        }
    }
    ctxt.alloc_cur = apc_sma_malloc(
        sma,
        ctxt.size,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut apc_cache_entry_t) -> ()>,
            apc_sma_malloc_init_f,
        >(
            Some(
                apc_persist_sma_init_entry
                    as unsafe extern "C" fn(*mut apc_cache_entry_t) -> (),
            ),
        ),
    ) as *mut ::core::ffi::c_char;
    ctxt.alloc = ctxt.alloc_cur;
    if php_zend_type_core::ptr_is_absent(ctxt.alloc.is_null()) {
        apc_persist_destroy_context(&raw mut ctxt);
        return ::core::ptr::null_mut::<apc_cache_entry_t>();
    }
    entry = apc_persist_create_entry(&raw mut ctxt, key, val);
    (*entry).mem_size = ctxt.size as zend_long;
    apc_persist_destroy_context(&raw mut ctxt);
    return entry;
}
#[inline]
unsafe extern "C" fn apc_unpersist_compute_pointer(
    mut off: *mut ::core::ffi::c_void,
    mut ctxt: *mut apc_unpersist_context_t,
) -> *mut ::core::ffi::c_void {
    '_c2rust_label: {
        if (off as uintptr_t)
            < (*((*ctxt).alloc as *mut apc_cache_entry_t)).mem_size as uintptr_t
        {} else {
            __assert_fail(
                b"(uintptr_t)off < (uintptr_t)((apc_cache_entry_t *)ctxt->alloc)->mem_size\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_persist.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                564 as ::core::ffi::c_uint,
                b"void *apc_unpersist_compute_pointer(void *, apc_unpersist_context_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ((*ctxt).alloc as uintptr_t).wrapping_add(off as uintptr_t)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn apc_unpersist_zval(
    mut ctxt: *mut apc_unpersist_context_t,
    mut zv: *mut zval,
) {
    if (zval_get_type(zv) as ::core::ffi::c_int) < IS_STRING {
        return;
    }
    (*zv).value.ptr = apc_unpersist_compute_pointer((*zv).value.ptr, ctxt);
    apc_unpersist_zval_impl(ctxt, zv);
}
unsafe extern "C" fn apc_unpersist_serialized(
    mut ctxt: *mut apc_unpersist_context_t,
    mut dst: *mut zval,
    mut str: *mut zend_string,
    mut serializer: *mut apc_serializer_t,
) -> zend_bool {
    let mut unserialize: apc_unserialize_t = Some(
        php_apc_unserializer
            as unsafe extern "C" fn(
                *mut zval,
                *mut ::core::ffi::c_uchar,
                size_t,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    );
    let mut config: *mut ::core::ffi::c_void = NULL_0;
    if php_zend_type_core::ptr_is_present(serializer.is_null()) {
        unserialize = (*serializer).unserialize;
        config = (*serializer).config;
    }
    str = apc_unpersist_compute_pointer(str as *mut ::core::ffi::c_void, ctxt)
        as *mut zend_string;
    if unserialize
        .expect(
            "non-null function pointer",
        )(
        dst,
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        (*str).len,
        config,
    ) != 0
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    (*dst).u1.type_info = IS_NULL as uint32_t;
    return 0 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn apc_unpersist_get_already_copied(
    mut ctxt: *mut apc_unpersist_context_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if (*ctxt).memoization_needed {
        return zend_hash_index_find_ptr(
            &raw mut (*ctxt).already_copied,
            apc_shr3(ptr as uintptr_t as zend_ulong),
        );
    }
    return NULL_0;
}
#[inline]
unsafe extern "C" fn apc_unpersist_add_already_copied(
    mut ctxt: *mut apc_unpersist_context_t,
    mut old_ptr: *const ::core::ffi::c_void,
    mut new_ptr: *mut ::core::ffi::c_void,
) {
    if (*ctxt).memoization_needed {
        zend_hash_index_add_new_ptr(
            &raw mut (*ctxt).already_copied,
            apc_shr3(old_ptr as uintptr_t as zend_ulong),
            new_ptr,
        );
    }
}
unsafe extern "C" fn apc_unpersist_zstr(
    mut ctxt: *mut apc_unpersist_context_t,
    mut orig_str: *const zend_string,
) -> *mut zend_string {
    let mut str: *mut zend_string = zend_string_init(
        &raw const (*orig_str).val as *const ::core::ffi::c_char,
        (*orig_str).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*str).h = (*orig_str).h;
    apc_unpersist_add_already_copied(
        ctxt,
        orig_str as *const ::core::ffi::c_void,
        str as *mut ::core::ffi::c_void,
    );
    return str;
}
unsafe extern "C" fn apc_unpersist_ref(
    mut ctxt: *mut apc_unpersist_context_t,
    mut orig_ref: *const zend_reference,
) -> *mut zend_reference {
    let mut ref_0: *mut zend_reference = (if 0 != 0 {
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
    apc_unpersist_add_already_copied(
        ctxt,
        orig_ref as *const ::core::ffi::c_void,
        ref_0 as *mut ::core::ffi::c_void,
    );
    zend_gc_set_refcount(&raw mut (*ref_0).gc, 1 as uint32_t);
    (*ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
    (*ref_0).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    let mut _z1: *mut zval = &raw mut (*ref_0).val;
    let mut _z2: *const zval = &raw const (*orig_ref).val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    apc_unpersist_zval(ctxt, &raw mut (*ref_0).val);
    return ref_0;
}
#[inline(always)]
unsafe extern "C" fn apc_compute_ht_data_size(mut ht: *const HashTable) -> size_t {
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        return ((*ht).nTableSize as size_t)
            .wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            );
    }
    return ((*ht).nTableSize as size_t)
        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
        .wrapping_add(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
        );
}
unsafe extern "C" fn apc_unpersist_ht(
    mut ctxt: *mut apc_unpersist_context_t,
    mut orig_ht: *const HashTable,
) -> *mut zend_array {
    let mut ht: *mut HashTable = (if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    apc_unpersist_add_already_copied(
        ctxt,
        orig_ht as *const ::core::ffi::c_void,
        ht as *mut ::core::ffi::c_void,
    );
    memcpy(
        ht as *mut ::core::ffi::c_void,
        orig_ht as *const ::core::ffi::c_void,
        ::core::mem::size_of::<HashTable>() as size_t,
    );
    (*ht).gc.u.type_info = GC_ARRAY as uint32_t;
    (*ht).c2rust_unnamed.arData = ((if 0 != 0 {
        (if apc_compute_ht_data_size(ht) <= 8 as size_t {
            _emalloc_8()
        } else {
            (if apc_compute_ht_data_size(ht) <= 16 as size_t {
                _emalloc_16()
            } else {
                (if apc_compute_ht_data_size(ht) <= 24 as size_t {
                    _emalloc_24()
                } else {
                    (if apc_compute_ht_data_size(ht) <= 32 as size_t {
                        _emalloc_32()
                    } else {
                        (if apc_compute_ht_data_size(ht) <= 40 as size_t {
                            _emalloc_40()
                        } else {
                            (if apc_compute_ht_data_size(ht) <= 48 as size_t {
                                _emalloc_48()
                            } else {
                                (if apc_compute_ht_data_size(ht) <= 56 as size_t {
                                    _emalloc_56()
                                } else {
                                    (if apc_compute_ht_data_size(ht) <= 64 as size_t {
                                        _emalloc_64()
                                    } else {
                                        (if apc_compute_ht_data_size(ht) <= 80 as size_t {
                                            _emalloc_80()
                                        } else {
                                            (if apc_compute_ht_data_size(ht) <= 96 as size_t {
                                                _emalloc_96()
                                            } else {
                                                (if apc_compute_ht_data_size(ht) <= 112 as size_t {
                                                    _emalloc_112()
                                                } else {
                                                    (if apc_compute_ht_data_size(ht) <= 128 as size_t {
                                                        _emalloc_128()
                                                    } else {
                                                        (if apc_compute_ht_data_size(ht) <= 160 as size_t {
                                                            _emalloc_160()
                                                        } else {
                                                            (if apc_compute_ht_data_size(ht) <= 192 as size_t {
                                                                _emalloc_192()
                                                            } else {
                                                                (if apc_compute_ht_data_size(ht) <= 224 as size_t {
                                                                    _emalloc_224()
                                                                } else {
                                                                    (if apc_compute_ht_data_size(ht) <= 256 as size_t {
                                                                        _emalloc_256()
                                                                    } else {
                                                                        (if apc_compute_ht_data_size(ht) <= 320 as size_t {
                                                                            _emalloc_320()
                                                                        } else {
                                                                            (if apc_compute_ht_data_size(ht) <= 384 as size_t {
                                                                                _emalloc_384()
                                                                            } else {
                                                                                (if apc_compute_ht_data_size(ht) <= 448 as size_t {
                                                                                    _emalloc_448()
                                                                                } else {
                                                                                    (if apc_compute_ht_data_size(ht) <= 512 as size_t {
                                                                                        _emalloc_512()
                                                                                    } else {
                                                                                        (if apc_compute_ht_data_size(ht) <= 640 as size_t {
                                                                                            _emalloc_640()
                                                                                        } else {
                                                                                            (if apc_compute_ht_data_size(ht) <= 768 as size_t {
                                                                                                _emalloc_768()
                                                                                            } else {
                                                                                                (if apc_compute_ht_data_size(ht) <= 896 as size_t {
                                                                                                    _emalloc_896()
                                                                                                } else {
                                                                                                    (if apc_compute_ht_data_size(ht) <= 1024 as size_t {
                                                                                                        _emalloc_1024()
                                                                                                    } else {
                                                                                                        (if apc_compute_ht_data_size(ht) <= 1280 as size_t {
                                                                                                            _emalloc_1280()
                                                                                                        } else {
                                                                                                            (if apc_compute_ht_data_size(ht) <= 1536 as size_t {
                                                                                                                _emalloc_1536()
                                                                                                            } else {
                                                                                                                (if apc_compute_ht_data_size(ht) <= 1792 as size_t {
                                                                                                                    _emalloc_1792()
                                                                                                                } else {
                                                                                                                    (if apc_compute_ht_data_size(ht) <= 2048 as size_t {
                                                                                                                        _emalloc_2048()
                                                                                                                    } else {
                                                                                                                        (if apc_compute_ht_data_size(ht) <= 2560 as size_t {
                                                                                                                            _emalloc_2560()
                                                                                                                        } else {
                                                                                                                            (if apc_compute_ht_data_size(ht) <= 3072 as size_t {
                                                                                                                                _emalloc_3072()
                                                                                                                            } else {
                                                                                                                                (if apc_compute_ht_data_size(ht)
                                                                                                                                    <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                        * 1024 as ::core::ffi::c_int) as size_t)
                                                                                                                                        .wrapping_sub(
                                                                                                                                            (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                                                                                                                                * 1 as ::core::ffi::c_int) as size_t,
                                                                                                                                        )
                                                                                                                                {
                                                                                                                                    _emalloc_large(apc_compute_ht_data_size(ht))
                                                                                                                                } else {
                                                                                                                                    _emalloc_huge(apc_compute_ht_data_size(ht))
                                                                                                                                })
                                                                                                                            })
                                                                                                                        })
                                                                                                                    })
                                                                                                                })
                                                                                                            })
                                                                                                        })
                                                                                                    })
                                                                                                })
                                                                                            })
                                                                                        })
                                                                                    })
                                                                                })
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        })
                    })
                })
            })
        })
    } else {
        _emalloc(apc_compute_ht_data_size(ht))
    }) as *mut ::core::ffi::c_char)
        .offset(
            ((*ht).nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
    memcpy(
        ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
            .offset(
                -(((*ht).nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize),
            ) as *mut ::core::ffi::c_void,
        apc_unpersist_compute_pointer(
            ((*orig_ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                .offset(
                    -(((*orig_ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize),
                ) as *mut ::core::ffi::c_void,
            ctxt,
        ),
        ((*ht).nTableMask.wrapping_neg() as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
    );
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut p: *mut zval = (*ht).c2rust_unnamed.arPacked as *mut zval;
        let mut q: *mut zval = apc_unpersist_compute_pointer(
            (*orig_ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_void,
            ctxt,
        ) as *mut zval;
        let mut p_end: *mut zval = p.offset((*ht).nNumUsed as isize);
        while p < p_end {
            *p = *q;
            apc_unpersist_zval(ctxt, p);
            p = p.offset(1);
            q = q.offset(1);
        }
    } else if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_STATIC_KEYS as uint32_t) {
        let mut p_0: *mut Bucket = (*ht).c2rust_unnamed.arData;
        let mut q_0: *mut Bucket = apc_unpersist_compute_pointer(
            (*orig_ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            ctxt,
        ) as *mut Bucket;
        let mut p_end_0: *mut Bucket = p_0.offset((*ht).nNumUsed as isize);
        while p_0 < p_end_0 {
            *p_0 = *q_0;
            apc_unpersist_zval(ctxt, &raw mut (*p_0).val);
            p_0 = p_0.offset(1);
            q_0 = q_0.offset(1);
        }
    } else {
        let mut p_1: *mut Bucket = (*ht).c2rust_unnamed.arData;
        let mut q_1: *mut Bucket = apc_unpersist_compute_pointer(
            (*orig_ht).c2rust_unnamed.arData as *mut ::core::ffi::c_void,
            ctxt,
        ) as *mut Bucket;
        let mut p_end_1: *mut Bucket = p_1.offset((*ht).nNumUsed as isize);
        while p_1 < p_end_1 {
            if zval_get_type(&raw mut (*q_1).val) as ::core::ffi::c_int == IS_UNDEF {
                (*p_1).val.u1.type_info = IS_UNDEF as uint32_t;
            } else {
                (*p_1).val = (*q_1).val;
                (*p_1).h = (*q_1).h;
                if php_zend_type_core::ptr_is_present((*q_1).key.is_null()) {
                    (*p_1).key = zend_string_dup(
                        apc_unpersist_compute_pointer(
                            (*q_1).key as *mut ::core::ffi::c_void,
                            ctxt,
                        ) as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                } else {
                    (*p_1).key = ::core::ptr::null_mut::<zend_string>();
                }
                apc_unpersist_zval(ctxt, &raw mut (*p_1).val);
            }
            p_1 = p_1.offset(1);
            q_1 = q_1.offset(1);
        }
    }
    return ht as *mut zend_array;
}
unsafe extern "C" fn apc_unpersist_zval_impl(
    mut ctxt: *mut apc_unpersist_context_t,
    mut zv: *mut zval,
) {
    let mut ptr: *mut ::core::ffi::c_void = apc_unpersist_get_already_copied(
        ctxt,
        (*zv).value.counted as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        (*zv).value.counted = ptr as *mut zend_refcounted;
        zval_addref_p(zv as *mut zval);
        return;
    }
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING => {
            (*zv).value.str_0 = apc_unpersist_zstr(ctxt, (*zv).value.str_0)
                as *mut zend_string;
            return;
        }
        IS_REFERENCE => {
            (*zv).value.ref_0 = apc_unpersist_ref(ctxt, (*zv).value.ref_0);
            return;
        }
        IS_ARRAY => {
            if (*zv).value.arr == (*ctxt).alloc as *mut zend_array {
                let mut __z: *mut zval = zv;
                (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY as uint32_t;
                return;
            }
            (*zv).value.arr = apc_unpersist_ht(ctxt, (*zv).value.arr) as *mut zend_array;
            return;
        }
        _ => return,
    };
}
#[no_mangle]
pub unsafe extern "C" fn apc_unpersist(
    mut dst: *mut zval,
    mut entry: *const apc_cache_entry_t,
    mut serializer: *mut apc_serializer_t,
) -> zend_bool {
    let mut ctxt: apc_unpersist_context_t = _apc_unpersist_context_t {
        memoization_needed: false,
        already_copied: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        alloc: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    ctxt.alloc = entry as *mut ::core::ffi::c_char;
    if zval_get_type(&raw const (*entry).val) as ::core::ffi::c_int == IS_PTR {
        return apc_unpersist_serialized(
            &raw mut ctxt,
            dst,
            (*entry).val.value.ptr as *mut zend_string,
            serializer,
        );
    }
    ctxt.memoization_needed = 0 as ::core::ffi::c_int != 0;
    if zval_get_type(&raw const (*entry).val) as ::core::ffi::c_int == IS_ARRAY {
        ctxt.memoization_needed = 1 as ::core::ffi::c_int != 0;
        _zend_hash_init(
            &raw mut ctxt.already_copied,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    let mut _z1: *mut zval = dst;
    let mut _z2: *const zval = &raw const (*entry).val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    apc_unpersist_zval(&raw mut ctxt, dst);
    if ctxt.memoization_needed {
        zend_hash_destroy(&raw mut ctxt.already_copied);
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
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
