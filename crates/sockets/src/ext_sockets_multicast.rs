#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn convert_to_long(op: *mut zval);
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn ioctl(
        __fd: ::core::ffi::c_int,
        __request: ::core::ffi::c_ulong,
        ...
    ) -> ::core::ffi::c_int;
    fn if_nametoindex(__ifname: *const ::core::ffi::c_char) -> ::core::ffi::c_uint;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    static mut sockets_globals: zend_sockets_globals;
    fn sockets_strerror(error: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn php_set_inet46_addr(
        ss: *mut php_sockaddr_storage,
        ss_len: *mut socklen_t,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __caddr_t = *mut ::core::ffi::c_char;
pub type __socklen_t = ::core::ffi::c_uint;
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
pub type socklen_t = __socklen_t;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [::core::ffi::c_char; 118],
    pub __ss_align: ::core::ffi::c_ulong,
}
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct group_req {
    pub gr_interface: uint32_t,
    pub gr_group: sockaddr_storage,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct group_source_req {
    pub gsr_interface: uint32_t,
    pub gsr_group: sockaddr_storage,
    pub gsr_source: sockaddr_storage,
}
pub type php_sockaddr_storage = sockaddr_storage;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifmap {
    pub mem_start: ::core::ffi::c_ulong,
    pub mem_end: ::core::ffi::c_ulong,
    pub base_addr: ::core::ffi::c_ushort,
    pub irq: ::core::ffi::c_uchar,
    pub dma: ::core::ffi::c_uchar,
    pub port: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifreq {
    pub ifr_ifrn: C2RustUnnamed_16,
    pub ifr_ifru: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ifru_addr: sockaddr,
    pub ifru_dstaddr: sockaddr,
    pub ifru_broadaddr: sockaddr,
    pub ifru_netmask: sockaddr,
    pub ifru_hwaddr: sockaddr,
    pub ifru_flags: ::core::ffi::c_short,
    pub ifru_ivalue: ::core::ffi::c_int,
    pub ifru_mtu: ::core::ffi::c_int,
    pub ifru_map: ifmap,
    pub ifru_slave: [::core::ffi::c_char; 16],
    pub ifru_newname: [::core::ffi::c_char; 16],
    pub ifru_data: __caddr_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub ifrn_name: [::core::ffi::c_char; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifconf {
    pub ifc_len: ::core::ffi::c_int,
    pub ifc_ifcu: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub ifcu_buf: __caddr_t,
    pub ifcu_req: *mut ifreq,
}
pub type PHP_SOCKET = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_socket {
    pub bsd_socket: PHP_SOCKET,
    pub type_0: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub blocking: ::core::ffi::c_int,
    pub zstream: zval,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_sockets_globals {
    pub last_error: ::core::ffi::c_int,
    pub strerror_buf: *mut ::core::ffi::c_char,
}
pub type zend_sockets_globals = _zend_sockets_globals;
pub type source_op = ::core::ffi::c_uint;
pub const UNBLOCK_SOURCE: source_op = 3;
pub const BLOCK_SOURCE: source_op = 2;
pub const LEAVE_SOURCE: source_op = 1;
pub const JOIN_SOURCE: source_op = 0;
pub const SIOCGIFNAME: ::core::ffi::c_int = 0x8910 as ::core::ffi::c_int;
pub const SIOCGIFCONF: ::core::ffi::c_int = 0x8912 as ::core::ffi::c_int;
pub const SIOCGIFADDR: ::core::ffi::c_int = 0x8915 as ::core::ffi::c_int;
pub const SIOCGIFINDEX: ::core::ffi::c_int = 0x8933 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
    };
}
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const INADDR_ANY: in_addr_t = 0 as ::core::ffi::c_int as in_addr_t;
pub const MCAST_JOIN_GROUP: ::core::ffi::c_int = 42;
pub const MCAST_BLOCK_SOURCE: ::core::ffi::c_int = 43;
pub const MCAST_UNBLOCK_SOURCE: ::core::ffi::c_int = 44;
pub const MCAST_LEAVE_GROUP: ::core::ffi::c_int = 45;
pub const MCAST_JOIN_SOURCE_GROUP: ::core::ffi::c_int = 46;
pub const MCAST_LEAVE_SOURCE_GROUP: ::core::ffi::c_int = 47;
pub const IP_MULTICAST_IF: ::core::ffi::c_int = 32;
pub const IP_MULTICAST_TTL: ::core::ffi::c_int = 33;
pub const IP_MULTICAST_LOOP: ::core::ffi::c_int = 34;
pub const IPV6_MULTICAST_IF: ::core::ffi::c_int = 17;
pub const IPV6_MULTICAST_HOPS: ::core::ffi::c_int = 18;
pub const IPV6_MULTICAST_LOOP: ::core::ffi::c_int = 19;
#[no_mangle]
pub unsafe extern "C" fn php_string_to_if_index(
    mut val: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut ind: ::core::ffi::c_uint = 0;
    ind = if_nametoindex(val);
    if ind == 0 as ::core::ffi::c_uint {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No interface with name \"%s\" could be found\0" as *const u8
                as *const ::core::ffi::c_char,
            val,
        );
        return FAILURE;
    } else {
        *out = ind;
        return SUCCESS;
    };
}
unsafe extern "C" fn php_get_if_index_from_zval(
    mut val: *mut zval,
    mut out: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut ret: ::core::ffi::c_int = 0;
    if zval_get_type(val) as ::core::ffi::c_int == IS_LONG {
        if php_zend_type_core::value_is_negative((*val).value.lval)
            || (*val).value.lval as zend_ulong > UINT_MAX as zend_ulong
        {
            zend_value_error(
                b"Index must be between 0 and %u\0" as *const u8
                    as *const ::core::ffi::c_char,
                UINT_MAX,
            );
            return FAILURE;
        }
        *out = (*val).value.lval as ::core::ffi::c_uint;
        ret = SUCCESS as ::core::ffi::c_int;
    } else {
        let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut str: *mut zend_string = zval_try_get_tmp_string(
            val as *mut zval,
            &raw mut tmp_str,
        );
        if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return FAILURE;
        }
        ret = php_string_to_if_index(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            out,
        ) as ::core::ffi::c_int;
        zend_tmp_string_release(tmp_str);
    }
    return ret as zend_result;
}
unsafe extern "C" fn php_get_if_index_from_array(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut sock: *mut php_socket,
    mut if_index: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    val = zend_hash_str_find(ht, key, strlen(key)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        *if_index = 0 as ::core::ffi::c_uint;
        return SUCCESS;
    }
    return php_get_if_index_from_zval(val, if_index);
}
unsafe extern "C" fn php_get_address_from_array(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut sock: *mut php_socket,
    mut ss: *mut php_sockaddr_storage,
    mut ss_len: *mut socklen_t,
) -> zend_result {
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    val = zend_hash_str_find(ht, key, strlen(key)) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        zend_value_error(
            b"No key \"%s\" passed in optval\0" as *const u8
                as *const ::core::ffi::c_char,
            key,
        );
        return FAILURE;
    }
    str = zval_try_get_tmp_string(val as *mut zval, &raw mut tmp_str);
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if php_set_inet46_addr(ss, ss_len, str, sock) == 0 {
        zend_tmp_string_release(tmp_str);
        return FAILURE;
    }
    zend_tmp_string_release(tmp_str);
    return SUCCESS;
}
unsafe extern "C" fn php_mcast_option_name(
    mut optname: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    match optname {
        PHP_MCAST_JOIN_GROUP => {
            return b"MCAST_JOIN_GROUP\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_LEAVE_GROUP => {
            return b"MCAST_LEAVE_GROUP\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_BLOCK_SOURCE => {
            return b"MCAST_BLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_UNBLOCK_SOURCE => {
            return b"MCAST_UNBLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        PHP_MCAST_JOIN_SOURCE_GROUP => {
            return b"MCAST_JOIN_SOURCE_GROUP\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        PHP_MCAST_LEAVE_SOURCE_GROUP => {
            return b"MCAST_LEAVE_SOURCE_GROUP\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn php_do_mcast_opt(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> zend_result {
    let mut current_block: u64;
    let mut opt_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut retval: ::core::ffi::c_int = 0;
    let mut mcast_req_fun: Option<
        unsafe extern "C" fn(
            *mut php_socket,
            ::core::ffi::c_int,
            *mut sockaddr,
            socklen_t,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    > = None;
    let mut mcast_sreq_fun: Option<
        unsafe extern "C" fn(
            *mut php_socket,
            ::core::ffi::c_int,
            *mut sockaddr,
            socklen_t,
            *mut sockaddr,
            socklen_t,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    > = None;
    match optname {
        PHP_MCAST_JOIN_GROUP => {
            mcast_req_fun = Some(
                php_mcast_join
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 15427931788582360902;
        }
        PHP_MCAST_LEAVE_GROUP => {
            mcast_req_fun = Some(
                php_mcast_leave
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 15427931788582360902;
        }
        PHP_MCAST_BLOCK_SOURCE => {
            mcast_sreq_fun = Some(
                php_mcast_block_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_UNBLOCK_SOURCE => {
            mcast_sreq_fun = Some(
                php_mcast_unblock_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_JOIN_SOURCE_GROUP => {
            mcast_sreq_fun = Some(
                php_mcast_join_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        PHP_MCAST_LEAVE_SOURCE_GROUP => {
            mcast_sreq_fun = Some(
                php_mcast_leave_source
                    as unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut php_socket,
                        ::core::ffi::c_int,
                        *mut sockaddr,
                        socklen_t,
                        *mut sockaddr,
                        socklen_t,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
                >;
            current_block = 16203760046146113240;
        }
        _ => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unexpected option in php_do_mcast_opt (level %d, option %d). This is a bug.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                level,
                optname,
            );
            return FAILURE;
        }
    }
    match current_block {
        15427931788582360902 => {
            let mut group: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut glen: socklen_t = 0;
            if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                if (zval_get_type(arg4) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_argument_type_error(
                        4 as uint32_t,
                        b"must be of type array when argument #3 ($option) is %s, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        php_mcast_option_name(optname),
                        zend_zval_value_name(arg4),
                    );
                    return FAILURE;
                } else {
                    opt_ht = (*(*(*arg4).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*arg4).value.obj as *mut zend_object);
                }
            } else {
                opt_ht = (*arg4).value.arr as *mut HashTable;
            }
            if php_get_address_from_array(
                opt_ht,
                b"group\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut group,
                &raw mut glen,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_if_index_from_array(
                opt_ht,
                b"interface\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut if_index,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            retval = mcast_req_fun
                .expect(
                    "non-null function pointer",
                )(php_sock, level, &raw mut group as *mut sockaddr, glen, if_index);
        }
        _ => {
            let mut group_0: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut source: php_sockaddr_storage = sockaddr_storage {
                ss_family: 0 as sa_family_t,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            let mut glen_0: socklen_t = 0;
            let mut slen: socklen_t = 0;
            if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                if (zval_get_type(arg4) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_argument_type_error(
                        4 as uint32_t,
                        b"must be of type array when argument #3 ($option) is %s, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        php_mcast_option_name(optname),
                        zend_zval_value_name(arg4),
                    );
                    return FAILURE;
                } else {
                    opt_ht = (*(*(*arg4).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*arg4).value.obj as *mut zend_object);
                }
            } else {
                opt_ht = (*arg4).value.arr as *mut HashTable;
            }
            if php_get_address_from_array(
                opt_ht,
                b"group\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut group_0,
                &raw mut glen_0,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_address_from_array(
                opt_ht,
                b"source\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut source,
                &raw mut slen,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            if php_get_if_index_from_array(
                opt_ht,
                b"interface\0" as *const u8 as *const ::core::ffi::c_char,
                php_sock,
                &raw mut if_index,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE;
            }
            retval = mcast_sreq_fun
                .expect(
                    "non-null function pointer",
                )(
                php_sock,
                level,
                &raw mut group_0 as *mut sockaddr,
                glen_0,
                &raw mut source as *mut sockaddr,
                slen,
                if_index,
            );
        }
    }
    if retval != 0 as ::core::ffi::c_int {
        if retval != -(2 as ::core::ffi::c_int) {
            let mut _err: ::core::ffi::c_int = *__errno_location();
            (*php_sock).error = _err;
            sockets_globals.last_error = _err;
            if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Unable to set socket option\0" as *const u8
                        as *const ::core::ffi::c_char,
                    _err,
                    sockets_strerror(_err),
                );
            }
        }
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_do_setsockopt_ip_mcast(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut if_addr: in_addr = in_addr { s_addr: 0 };
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut optlen: socklen_t = 0;
    let mut ipv4_mcast_ttl_lback: ::core::ffi::c_uchar = 0;
    let mut retval: ::core::ffi::c_int = 0;
    match optname {
        PHP_MCAST_JOIN_GROUP
        | PHP_MCAST_LEAVE_GROUP
        | PHP_MCAST_BLOCK_SOURCE
        | PHP_MCAST_UNBLOCK_SOURCE
        | PHP_MCAST_JOIN_SOURCE_GROUP
        | PHP_MCAST_LEAVE_SOURCE_GROUP => {
            if php_do_mcast_opt(php_sock, level, optname, arg4) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int
            } else {
                return SUCCESS as ::core::ffi::c_int
            }
        }
        IP_MULTICAST_IF => {
            if php_get_if_index_from_zval(arg4, &raw mut if_index) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_if_index_to_addr4(if_index, php_sock, &raw mut if_addr)
                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            opt_ptr = &raw mut if_addr as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<in_addr>() as socklen_t;
            current_block = 8884095853328620665;
        }
        IP_MULTICAST_LOOP => {
            ipv4_mcast_ttl_lback = zend_is_true(arg4) as ::core::ffi::c_uchar;
            current_block = 5982501139675992615;
        }
        IP_MULTICAST_TTL => {
            convert_to_long(arg4 as *mut zval);
            if php_zend_type_core::value_is_negative((*arg4).value.lval)
                || (*arg4).value.lval > 255 as zend_long
            {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be between 0 and 255\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            ipv4_mcast_ttl_lback = (*arg4).value.lval as ::core::ffi::c_uchar;
            current_block = 5982501139675992615;
        }
        _ => return 1 as ::core::ffi::c_int,
    }
    match current_block {
        5982501139675992615 => {
            opt_ptr = &raw mut ipv4_mcast_ttl_lback as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_uchar>() as socklen_t;
        }
        _ => {}
    }
    retval = setsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level,
        optname,
        opt_ptr,
        optlen,
    );
    if retval != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to set socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_do_setsockopt_ipv6_mcast(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut if_index: ::core::ffi::c_uint = 0;
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut optlen: socklen_t = 0;
    let mut ov: ::core::ffi::c_int = 0;
    let mut retval: ::core::ffi::c_int = 0;
    match optname {
        PHP_MCAST_JOIN_GROUP
        | PHP_MCAST_LEAVE_GROUP
        | PHP_MCAST_BLOCK_SOURCE
        | PHP_MCAST_UNBLOCK_SOURCE
        | PHP_MCAST_JOIN_SOURCE_GROUP
        | PHP_MCAST_LEAVE_SOURCE_GROUP => {
            if php_do_mcast_opt(php_sock, level, optname, arg4) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int
            } else {
                return SUCCESS as ::core::ffi::c_int
            }
        }
        IPV6_MULTICAST_IF => {
            if php_get_if_index_from_zval(arg4, &raw mut if_index) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            opt_ptr = &raw mut if_index as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_uint>() as socklen_t;
            current_block = 12950558994478428268;
        }
        IPV6_MULTICAST_LOOP => {
            ov = zend_is_true(arg4) as ::core::ffi::c_int;
            current_block = 3463637828644177818;
        }
        IPV6_MULTICAST_HOPS => {
            convert_to_long(arg4 as *mut zval);
            if (*arg4).value.lval < -(1 as zend_long)
                || (*arg4).value.lval > 255 as zend_long
            {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be between -1 and 255\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            ov = (*arg4).value.lval as ::core::ffi::c_int;
            current_block = 3463637828644177818;
        }
        _ => return 1 as ::core::ffi::c_int,
    }
    match current_block {
        3463637828644177818 => {
            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
            optlen = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
        }
        _ => {}
    }
    retval = setsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level,
        optname,
        opt_ptr,
        optlen,
    );
    if retval != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to set socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_join(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_join_leave(
        sock,
        level,
        group,
        group_len,
        if_index,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_leave(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_join_leave(
        sock,
        level,
        group,
        group_len,
        if_index,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_join_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        JOIN_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_leave_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        LEAVE_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_block_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        BLOCK_SOURCE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_mcast_unblock_source(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return _php_mcast_source_op(
        sock,
        level,
        group,
        group_len,
        source,
        source_len,
        if_index,
        UNBLOCK_SOURCE,
    );
}
unsafe extern "C" fn _php_mcast_join_leave(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
    mut join: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut greq: group_req = group_req {
        gr_interface: 0 as uint32_t,
        gr_group: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
    };
    memcpy(
        &raw mut greq.gr_group as *mut ::core::ffi::c_void,
        group as *const ::core::ffi::c_void,
        group_len as size_t,
    );
    greq.gr_interface = if_index as uint32_t;
    return setsockopt(
        (*sock).bsd_socket as ::core::ffi::c_int,
        level,
        if php_zend_type_core::value_is_nonzero(join) { MCAST_JOIN_GROUP } else { MCAST_LEAVE_GROUP },
        &raw mut greq as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<group_req>() as socklen_t,
    );
}
unsafe extern "C" fn _php_mcast_source_op(
    mut sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut group: *mut sockaddr,
    mut group_len: socklen_t,
    mut source: *mut sockaddr,
    mut source_len: socklen_t,
    mut if_index: ::core::ffi::c_uint,
    mut sop: source_op,
) -> ::core::ffi::c_int {
    let mut gsreq: group_source_req = group_source_req {
        gsr_interface: 0 as uint32_t,
        gsr_group: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
        gsr_source: sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        },
    };
    memcpy(
        &raw mut gsreq.gsr_group as *mut ::core::ffi::c_void,
        group as *const ::core::ffi::c_void,
        group_len as size_t,
    );
    memcpy(
        &raw mut gsreq.gsr_source as *mut ::core::ffi::c_void,
        source as *const ::core::ffi::c_void,
        source_len as size_t,
    );
    gsreq.gsr_interface = if_index as uint32_t;
    return setsockopt(
        (*sock).bsd_socket as ::core::ffi::c_int,
        level,
        _php_source_op_to_rfc3678_op(sop),
        &raw mut gsreq as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<group_source_req>() as socklen_t,
    );
}
unsafe extern "C" fn _php_source_op_to_rfc3678_op(
    mut sop: source_op,
) -> ::core::ffi::c_int {
    match sop as ::core::ffi::c_uint {
        0 => return MCAST_JOIN_SOURCE_GROUP,
        1 => return MCAST_LEAVE_SOURCE_GROUP,
        2 => return MCAST_BLOCK_SOURCE,
        3 => return MCAST_UNBLOCK_SOURCE,
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_if_index_to_addr4(
    mut if_index: ::core::ffi::c_uint,
    mut php_sock: *mut php_socket,
    mut out_addr: *mut in_addr,
) -> zend_result {
    let mut if_req: ifreq = ifreq {
        ifr_ifrn: C2RustUnnamed_16 {
            ifrn_name: [0; 16],
        },
        ifr_ifru: C2RustUnnamed_15 {
            ifru_addr: sockaddr {
                sa_family: 0,
                sa_data: [0; 14],
            },
        },
    };
    if if_index == 0 as ::core::ffi::c_uint {
        (*out_addr).s_addr = INADDR_ANY;
        return SUCCESS;
    }
    if_req.ifr_ifru.ifru_ivalue = if_index as ::core::ffi::c_int;
    if ioctl(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        SIOCGIFNAME as ::core::ffi::c_ulong,
        &raw mut if_req,
    ) == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed obtaining address for interface %u: error %d\0" as *const u8
                as *const ::core::ffi::c_char,
            if_index,
            *__errno_location(),
        );
        return FAILURE;
    }
    if ioctl(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        SIOCGIFADDR as ::core::ffi::c_ulong,
        &raw mut if_req,
    ) == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed obtaining address for interface %u: error %d\0" as *const u8
                as *const ::core::ffi::c_char,
            if_index,
            *__errno_location(),
        );
        return FAILURE;
    }
    memcpy(
        out_addr as *mut ::core::ffi::c_void,
        &raw mut (*(&raw mut if_req.ifr_ifru.ifru_addr as *mut sockaddr_in)).sin_addr
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<in_addr>() as size_t,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_add4_to_if_index(
    mut addr: *mut in_addr,
    mut php_sock: *mut php_socket,
    mut if_index: *mut ::core::ffi::c_uint,
) -> zend_result {
    let mut current_block: u64;
    let mut if_conf: ifconf = ifconf {
        ifc_len: 0 as ::core::ffi::c_int,
        ifc_ifcu: C2RustUnnamed_17 {
            ifcu_buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
    };
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lastsize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut entry_len: size_t = 0;
    if (*addr).s_addr == INADDR_ANY {
        *if_index = 0 as ::core::ffi::c_uint;
        return SUCCESS;
    }
    loop {
        size = (size as ::core::ffi::c_ulong)
            .wrapping_add(
                (5 as usize).wrapping_mul(::core::mem::size_of::<ifreq>() as usize)
                    as ::core::ffi::c_ulong,
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        buf = _ecalloc(size as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
        if_conf.ifc_len = size;
        if_conf.ifc_ifcu.ifcu_buf = buf as __caddr_t;
        if ioctl(
            (*php_sock).bsd_socket as ::core::ffi::c_int,
            SIOCGIFCONF as ::core::ffi::c_ulong,
            &raw mut if_conf as *mut ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
            && (*__errno_location() != EINVAL || lastsize != 0 as ::core::ffi::c_int)
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed obtaining interfaces list: error %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                *__errno_location(),
            );
            current_block = 12909383462765619861;
            break;
        } else {
            if if_conf.ifc_len == lastsize {
                current_block = 12349973810996921269;
                break;
            }
            lastsize = if_conf.ifc_len;
            _efree(buf as *mut ::core::ffi::c_void);
            buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    match current_block {
        12349973810996921269 => {
            p = if_conf.ifc_ifcu.ifcu_buf as *mut ::core::ffi::c_char;
            loop {
                if !(p < if_conf.ifc_ifcu.ifcu_buf.offset(if_conf.ifc_len as isize)) {
                    current_block = 2719512138335094285;
                    break;
                }
                let mut cur_req: ifreq = ifreq {
                    ifr_ifrn: C2RustUnnamed_16 {
                        ifrn_name: [0; 16],
                    },
                    ifr_ifru: C2RustUnnamed_15 {
                        ifru_addr: sockaddr {
                            sa_family: 0,
                            sa_data: [0; 14],
                        },
                    },
                };
                memcpy(
                    &raw mut cur_req as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<ifreq>() as size_t,
                );
                entry_len = (::core::mem::size_of::<sockaddr>() as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                    ) as size_t;
                entry_len = if entry_len > ::core::mem::size_of::<ifreq>() as usize {
                    entry_len
                } else {
                    ::core::mem::size_of::<ifreq>() as size_t
                };
                if (*&raw mut cur_req.ifr_ifru.ifru_addr).sa_family as ::core::ffi::c_int
                    == AF_INET
                    && (*(&raw mut cur_req.ifr_ifru.ifru_addr as *mut sockaddr_in))
                        .sin_addr
                        .s_addr == (*addr).s_addr
                {
                    if ioctl(
                        (*php_sock).bsd_socket as ::core::ffi::c_int,
                        SIOCGIFINDEX as ::core::ffi::c_ulong,
                        &raw mut cur_req as *mut ::core::ffi::c_char,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Error converting interface name to index: error %d\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *__errno_location(),
                        );
                        current_block = 12909383462765619861;
                        break;
                    } else {
                        *if_index = cur_req.ifr_ifru.ifru_ivalue as ::core::ffi::c_uint;
                        _efree(buf as *mut ::core::ffi::c_void);
                        return SUCCESS;
                    }
                } else {
                    p = p.offset(entry_len as isize);
                }
            }
            match current_block {
                12909383462765619861 => {}
                _ => {
                    let mut addr_str: [::core::ffi::c_char; 17] = [
                        0 as ::core::ffi::c_int as ::core::ffi::c_char,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ];
                    inet_ntop(
                        AF_INET,
                        addr as *const ::core::ffi::c_void,
                        &raw mut addr_str as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as socklen_t,
                    );
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"The interface with IP address %s was not found\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut addr_str as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(buf.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    return FAILURE;
}
pub const PHP_MCAST_JOIN_GROUP: ::core::ffi::c_int = MCAST_JOIN_GROUP;
pub const PHP_MCAST_LEAVE_GROUP: ::core::ffi::c_int = MCAST_LEAVE_GROUP;
pub const PHP_MCAST_BLOCK_SOURCE: ::core::ffi::c_int = MCAST_BLOCK_SOURCE;
pub const PHP_MCAST_UNBLOCK_SOURCE: ::core::ffi::c_int = MCAST_UNBLOCK_SOURCE;
pub const PHP_MCAST_JOIN_SOURCE_GROUP: ::core::ffi::c_int = MCAST_JOIN_SOURCE_GROUP;
pub const PHP_MCAST_LEAVE_SOURCE_GROUP: ::core::ffi::c_int = MCAST_LEAVE_SOURCE_GROUP;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
