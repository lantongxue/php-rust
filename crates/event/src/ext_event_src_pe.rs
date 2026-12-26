#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct event {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bufferevent {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evbuffer {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evconnlistener {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_ctx_st {
    _private: [u8; 0],
}
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn convert_to_boolean(op: *mut zval);
    fn event_pending(
        ev: *const event,
        events: ::core::ffi::c_short,
        tv: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn bufferevent_priority_set(
        bufev: *mut bufferevent,
        pri: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bufferevent_getfd(bufev: *mut bufferevent) -> ::core::ffi::c_int;
    fn bufferevent_get_input(bufev: *mut bufferevent) -> *mut evbuffer;
    fn bufferevent_get_output(bufev: *mut bufferevent) -> *mut evbuffer;
    fn evbuffer_get_length(buf: *const evbuffer) -> size_t;
    fn evbuffer_get_contiguous_space(buf: *const evbuffer) -> size_t;
    fn evconnlistener_get_fd(lev: *mut evconnlistener) -> ::core::ffi::c_int;
    fn bufferevent_openssl_get_allow_dirty_shutdown(
        bev: *mut bufferevent,
    ) -> ::core::ffi::c_int;
    fn bufferevent_openssl_set_allow_dirty_shutdown(
        bev: *mut bufferevent,
        allow_dirty_shutdown: ::core::ffi::c_int,
    );
    static mut php_event_buffer_ce: *mut zend_class_entry;
    fn _php_event_ssl_ctx_set_private_key(
        ctx: *mut SSL_CTX,
        private_key: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _php_event_ssl_ctx_set_local_cert(
        ctx: *mut SSL_CTX,
        certfile: *const ::core::ffi::c_char,
        private_key: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub type zend_bool = bool;
pub type SSL_CTX = ssl_ctx_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_callback_t {
    pub func_name: zval,
    pub fci_cache: zend_fcall_info_cache,
}
pub type php_event_callback_t = _php_event_callback_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_t {
    pub event: *mut event,
    pub base_obj: *mut zend_object,
    pub stream_res: *mut zend_resource,
    pub data: zval,
    pub cb: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_t = _php_event_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_bevent_t {
    pub bevent: *mut bufferevent,
    pub _internal: ::core::ffi::c_int,
    pub self_0: zval,
    pub data: zval,
    pub input: zval,
    pub output: zval,
    pub base: zval,
    pub cb_read: php_event_callback_t,
    pub cb_write: php_event_callback_t,
    pub cb_event: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_bevent_t = _php_event_bevent_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_buffer_t {
    pub internal: zend_bool,
    pub buf: *mut evbuffer,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_buffer_t = _php_event_buffer_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_listener_t {
    pub listener: *mut evconnlistener,
    pub base_obj: *mut zend_object,
    pub self_0: zval,
    pub data: zval,
    pub cb: php_event_callback_t,
    pub cb_err: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_listener_t = _php_event_listener_t;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const PHP_EVENT_OPT_VERIFY_CLIENT_ONCE: C2RustUnnamed_15 = 17;
pub const PHP_EVENT_OPT_REQUIRE_CLIENT_CERT: C2RustUnnamed_15 = 16;
pub const PHP_EVENT_OPT_CIPHER_SERVER_PREFERENCE: C2RustUnnamed_15 = 15;
pub const PHP_EVENT_OPT_NO_TLSv1_2: C2RustUnnamed_15 = 14;
pub const PHP_EVENT_OPT_NO_TLSv1_1: C2RustUnnamed_15 = 13;
pub const PHP_EVENT_OPT_NO_TLSv1: C2RustUnnamed_15 = 12;
pub const PHP_EVENT_OPT_NO_SSLv3: C2RustUnnamed_15 = 11;
pub const PHP_EVENT_OPT_NO_SSLv2: C2RustUnnamed_15 = 10;
pub const PHP_EVENT_OPT_CIPHERS: C2RustUnnamed_15 = 9;
pub const PHP_EVENT_OPT_VERIFY_DEPTH: C2RustUnnamed_15 = 8;
pub const PHP_EVENT_OPT_VERIFY_PEER: C2RustUnnamed_15 = 7;
pub const PHP_EVENT_OPT_ALLOW_SELF_SIGNED: C2RustUnnamed_15 = 6;
pub const PHP_EVENT_OPT_CA_PATH: C2RustUnnamed_15 = 5;
pub const PHP_EVENT_OPT_CA_FILE: C2RustUnnamed_15 = 4;
pub const PHP_EVENT_OPT_PASSPHRASE: C2RustUnnamed_15 = 3;
pub const PHP_EVENT_OPT_LOCAL_PK: C2RustUnnamed_15 = 2;
pub const PHP_EVENT_OPT_LOCAL_CERT: C2RustUnnamed_15 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_ssl_context_t {
    pub ctx: *mut SSL_CTX,
    pub ht: *mut HashTable,
    pub allow_self_signed: zend_bool,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_ssl_context_t = _php_event_ssl_context_t;
pub type php_event_prop_read_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval) -> *mut zval,
>;
pub type php_event_prop_write_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval) -> ::core::ffi::c_int,
>;
pub type php_event_prop_get_ptr_ptr_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut zval,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_property_entry_t {
    pub name: *const ::core::ffi::c_char,
    pub name_length: size_t,
    pub read_func: php_event_prop_read_t,
    pub write_func: php_event_prop_write_t,
    pub get_ptr_ptr_func: php_event_prop_get_ptr_ptr_t,
}
pub type php_event_property_entry_t = _php_event_property_entry_t;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
unsafe extern "C" fn _prop_write_zval(mut pz: *mut zval, mut value: *mut zval) {
    let mut __z: *mut zval = pz;
    let mut __zv: *mut zval = value;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    };
}
#[inline(always)]
unsafe extern "C" fn _prop_read_zval(mut pz: *mut zval, mut retval: *mut zval) {
    if zval_get_type(pz) as ::core::ffi::c_int == IS_UNDEF {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1: *mut zval = retval;
        let mut _z2: *const zval = pz;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    };
}
#[inline(always)]
unsafe extern "C" fn get_ssl_option(
    mut ht: *const HashTable,
    mut idx: zend_ulong,
) -> *mut zval {
    return if !ht.is_null() {
        zend_hash_index_find(ht, idx) as *mut zval
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
unsafe extern "C" fn event_pending_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut e: *mut php_event_t = obj as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    (*retval).u1.type_info = (if if event_pending(
        (*e).event,
        (0x2 as ::core::ffi::c_int | 0x4 as ::core::ffi::c_int
            | 0x8 as ::core::ffi::c_int | 0x1 as ::core::ffi::c_int)
            as ::core::ffi::c_short,
        ::core::ptr::null_mut::<timeval>(),
    ) != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return retval;
}
unsafe extern "C" fn event_data_prop_get_ptr_ptr(
    mut obj: *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut e: *mut php_event_t = obj as *mut php_event_t;
    return if (!e.is_null() && !(*e).event.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        &raw mut (*e).data
    } else {
        ::core::ptr::null_mut::<zval>()
    };
}
unsafe extern "C" fn event_data_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut e: *mut php_event_t = obj as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    _prop_read_zval(&raw mut (*e).data, retval);
    return retval;
}
unsafe extern "C" fn event_data_prop_write(
    mut obj: *mut ::core::ffi::c_void,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut e: *mut php_event_t = obj as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE as ::core::ffi::c_int;
    }
    _prop_write_zval(&raw mut (*e).data, value);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn event_buffer_length_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut b: *mut php_event_buffer_t = obj as *mut php_event_buffer_t;
    if b.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    let mut __z: *mut zval = retval;
    (*__z).value.lval = (if !(*b).buf.is_null() {
        evbuffer_get_length((*b).buf)
    } else {
        0 as size_t
    }) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return retval;
}
unsafe extern "C" fn event_buffer_contiguous_space_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut b: *mut php_event_buffer_t = obj as *mut php_event_buffer_t;
    if (*b).buf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    let mut __z: *mut zval = retval;
    (*__z).value.lval = evbuffer_get_contiguous_space((*b).buf) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return retval;
}
unsafe extern "C" fn event_listener_fd_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut l: *mut php_event_listener_t = obj as *mut php_event_listener_t;
    let mut fd: ::core::ffi::c_int = 0;
    if (*l).listener.is_null() {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    } else {
        fd = evconnlistener_get_fd((*l).listener);
        if fd == -(1 as ::core::ffi::c_int) {
            (*retval).u1.type_info = IS_NULL as uint32_t;
        } else {
            let mut __z: *mut zval = retval;
            (*__z).value.lval = fd as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
    }
    return retval;
}
unsafe extern "C" fn event_bevent_priority_prop_write(
    mut obj: *mut ::core::ffi::c_void,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    return if (bev.is_null() || (*bev).bevent.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || bufferevent_priority_set(
            (*bev).bevent,
            (*value).value.lval as ::core::ffi::c_int,
        ) != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    };
}
unsafe extern "C" fn event_bevent_priority_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    (*retval).u1.type_info = IS_NULL as uint32_t;
    return retval;
}
unsafe extern "C" fn event_bevent_fd_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut fd: ::core::ffi::c_int = 0;
    let mut b: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if (*b).bevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    fd = bufferevent_getfd((*b).bevent);
    if fd == -(1 as ::core::ffi::c_int) {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut __z: *mut zval = retval;
        (*__z).value.lval = fd as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    }
    return retval;
}
unsafe extern "C" fn event_bevent_input_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if (*bev).bevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    if zval_get_type(&raw mut (*bev).input) as ::core::ffi::c_int == IS_UNDEF {
        let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<
            php_event_buffer_t,
        >();
        object_init_ex(&raw mut (*bev).input, php_event_buffer_ce);
        b = if !(&raw mut (*bev).input).is_null() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            php_event_buffer_fetch_object((*bev).input.value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_buffer_t>()
        };
        (*b).buf = bufferevent_get_input((*bev).bevent);
        (*b).internal = 1 as ::core::ffi::c_int != 0;
    }
    let mut _z1: *mut zval = retval;
    let mut _z2: *const zval = &raw mut (*bev).input;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    return retval;
}
unsafe extern "C" fn event_bevent_output_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if (*bev).bevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zval>();
    }
    if zval_get_type(&raw mut (*bev).output) as ::core::ffi::c_int == IS_UNDEF {
        let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<
            php_event_buffer_t,
        >();
        object_init_ex(&raw mut (*bev).output, php_event_buffer_ce);
        b = if !(&raw mut (*bev).output).is_null() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            php_event_buffer_fetch_object((*bev).output.value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_buffer_t>()
        };
        (*b).buf = bufferevent_get_output((*bev).bevent);
        (*b).internal = 1 as ::core::ffi::c_int != 0;
    }
    let mut _z1: *mut zval = retval;
    let mut _z2: *const zval = &raw mut (*bev).output;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    return retval;
}
unsafe extern "C" fn event_bevent_input_prop_ptr_ptr(
    mut obj: *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if !bev.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && !(zval_get_type(&raw mut (*bev).input) as ::core::ffi::c_int == IS_UNDEF)
    {
        return &raw mut (*bev).input;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn event_bevent_output_prop_ptr_ptr(
    mut obj: *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if !bev.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && !(zval_get_type(&raw mut (*bev).output) as ::core::ffi::c_int == IS_UNDEF)
    {
        return &raw mut (*bev).output;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn event_bevent_allow_ssl_dirty_shutdown_prop_write(
    mut obj: *mut ::core::ffi::c_void,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    if !(!bev.is_null() && !(*bev).bevent.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    convert_to_boolean(value as *mut zval);
    bufferevent_openssl_set_allow_dirty_shutdown(
        (*bev).bevent,
        ((*value).u1.type_info == IS_TRUE as uint32_t) as ::core::ffi::c_int,
    );
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn event_bevent_allow_ssl_dirty_shutdown_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut bev: *mut php_event_bevent_t = obj as *mut php_event_bevent_t;
    (*retval).u1.type_info = (if if !(*bev).bevent.is_null() {
        (bufferevent_openssl_get_allow_dirty_shutdown((*bev).bevent) != 0)
            as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return retval;
}
unsafe extern "C" fn event_ssl_context_local_cert_prop_write(
    mut obj: *mut ::core::ffi::c_void,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut ectx: *mut php_event_ssl_context_t = obj as *mut php_event_ssl_context_t;
    let mut val: *mut zval = get_ssl_option(
        (*ectx).ht,
        PHP_EVENT_OPT_LOCAL_PK as ::core::ffi::c_int as zend_ulong,
    );
    let mut private_key: *mut ::core::ffi::c_char = if !val.is_null()
        && zval_get_type(val) as ::core::ffi::c_int == IS_STRING
    {
        &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    if (*ectx).ctx.is_null() || zval_get_type(value) as ::core::ffi::c_int != IS_STRING {
        return FAILURE as ::core::ffi::c_int;
    }
    return if _php_event_ssl_ctx_set_local_cert(
        (*ectx).ctx,
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
        private_key,
    ) != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    };
}
unsafe extern "C" fn event_ssl_context_local_cert_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut ectx: *mut php_event_ssl_context_t = obj as *mut php_event_ssl_context_t;
    let mut val: *mut zval = get_ssl_option(
        (*ectx).ht,
        PHP_EVENT_OPT_LOCAL_CERT as ::core::ffi::c_int as zend_ulong,
    );
    if !val.is_null() && zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*val).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return retval;
}
unsafe extern "C" fn event_ssl_context_local_pk_prop_write(
    mut obj: *mut ::core::ffi::c_void,
    mut value: *mut zval,
) -> ::core::ffi::c_int {
    let mut ectx: *mut php_event_ssl_context_t = obj as *mut php_event_ssl_context_t;
    return if _php_event_ssl_ctx_set_private_key(
        (*ectx).ctx,
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
    ) != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    };
}
unsafe extern "C" fn event_ssl_context_local_pk_prop_read(
    mut obj: *mut ::core::ffi::c_void,
    mut retval: *mut zval,
) -> *mut zval {
    let mut ectx: *mut php_event_ssl_context_t = obj as *mut php_event_ssl_context_t;
    let mut val: *mut zval = get_ssl_option(
        (*ectx).ht,
        PHP_EVENT_OPT_LOCAL_PK as ::core::ffi::c_int as zend_ulong,
    );
    if !val.is_null() && zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*val).value.str_0).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return retval;
}
#[no_mangle]
pub static mut event_property_entries: [php_event_property_entry_t; 3] = [_php_event_property_entry_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
    get_ptr_ptr_func: None,
}; 3];
#[no_mangle]
pub static mut event_bevent_property_entries: [php_event_property_entry_t; 6] = [_php_event_property_entry_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
    get_ptr_ptr_func: None,
}; 6];
#[no_mangle]
pub static mut event_buffer_property_entries: [php_event_property_entry_t; 3] = [_php_event_property_entry_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
    get_ptr_ptr_func: None,
}; 3];
#[no_mangle]
pub static mut event_listener_property_entries: [php_event_property_entry_t; 2] = [_php_event_property_entry_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
    get_ptr_ptr_func: None,
}; 2];
#[no_mangle]
pub static mut event_ssl_context_property_entries: [php_event_property_entry_t; 3] = [_php_event_property_entry_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_length: 0,
    read_func: None,
    write_func: None,
    get_ptr_ptr_func: None,
}; 3];
#[inline(always)]
unsafe extern "C" fn php_event_buffer_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_buffer_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_buffer_t
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    event_property_entries = [
        _php_event_property_entry_t {
            name: b"pending\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_pending_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_data_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: Some(
                event_data_prop_write
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            get_ptr_ptr_func: Some(
                event_data_prop_get_ptr_ptr
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut zval,
            ),
        },
        _php_event_property_entry_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
            get_ptr_ptr_func: None,
        },
    ];
    event_bevent_property_entries = [
        _php_event_property_entry_t {
            name: b"priority\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_bevent_priority_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: Some(
                event_bevent_priority_prop_write
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: b"fd\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_bevent_fd_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: b"input\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_bevent_input_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: Some(
                event_bevent_input_prop_ptr_ptr
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut zval,
            ),
        },
        _php_event_property_entry_t {
            name: b"output\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_bevent_output_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: Some(
                event_bevent_output_prop_ptr_ptr
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut zval,
            ),
        },
        _php_event_property_entry_t {
            name: b"allow_ssl_dirty_shutdown\0" as *const u8
                as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_bevent_allow_ssl_dirty_shutdown_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: Some(
                event_bevent_allow_ssl_dirty_shutdown_prop_write
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
            get_ptr_ptr_func: None,
        },
    ];
    event_buffer_property_entries = [
        _php_event_property_entry_t {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_buffer_length_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: b"contiguous_space\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_buffer_contiguous_space_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
            get_ptr_ptr_func: None,
        },
    ];
    event_listener_property_entries = [
        _php_event_property_entry_t {
            name: b"fd\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_listener_fd_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: None,
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
            get_ptr_ptr_func: None,
        },
    ];
    event_ssl_context_property_entries = [
        _php_event_property_entry_t {
            name: b"local_cert\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_ssl_context_local_cert_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: Some(
                event_ssl_context_local_cert_prop_write
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: b"local_pk\0" as *const u8 as *const ::core::ffi::c_char,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            read_func: Some(
                event_ssl_context_local_pk_prop_read
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> *mut zval,
            ),
            write_func: Some(
                event_ssl_context_local_pk_prop_write
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut zval,
                    ) -> ::core::ffi::c_int,
            ),
            get_ptr_ptr_func: None,
        },
        _php_event_property_entry_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_length: 0 as size_t,
            read_func: None,
            write_func: None,
            get_ptr_ptr_func: None,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
