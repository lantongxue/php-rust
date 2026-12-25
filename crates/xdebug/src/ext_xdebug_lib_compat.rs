#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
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
    fn zend_get_compiled_variable_name(
        op_array: *const zend_op_array,
        var: uint32_t,
    ) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn getpid() -> __pid_t;
    static mut zend_empty_string: *mut zend_string;
    fn php_setcookie(
        name: *mut zend_string,
        value: *mut zend_string,
        expires: time_t,
        path: *mut zend_string,
        domain: *mut zend_string,
        secure: bool,
        httponly: bool,
        samesite: *mut zend_string,
        partitioned: bool,
        url_encode: bool,
    ) -> zend_result;
    fn php_str_to_str(
        haystack: *const ::core::ffi::c_char,
        length: size_t,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    ) -> *mut zend_string;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, false_0 != 0);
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
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_to_str(
    mut haystack: *mut ::core::ffi::c_char,
    mut length: size_t,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut new_len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    new_str = php_str_to_str(
        haystack,
        length,
        needle as *mut ::core::ffi::c_char,
        needle_len,
        str as *mut ::core::ffi::c_char,
        str_len,
    );
    *new_len = (*new_str).len;
    retval = _estrndup(
        &raw mut (*new_str).val as *mut ::core::ffi::c_char,
        (*new_str).len,
    );
    zend_string_release(new_str as *mut zend_string);
    return retval;
}
static mut base64_table: [::core::ffi::c_char; 65] = [
    'A' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'C' as i32 as ::core::ffi::c_char,
    'D' as i32 as ::core::ffi::c_char,
    'E' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
    'G' as i32 as ::core::ffi::c_char,
    'H' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'J' as i32 as ::core::ffi::c_char,
    'K' as i32 as ::core::ffi::c_char,
    'L' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
    'N' as i32 as ::core::ffi::c_char,
    'O' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
    'Q' as i32 as ::core::ffi::c_char,
    'R' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
    'T' as i32 as ::core::ffi::c_char,
    'U' as i32 as ::core::ffi::c_char,
    'V' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'X' as i32 as ::core::ffi::c_char,
    'Y' as i32 as ::core::ffi::c_char,
    'Z' as i32 as ::core::ffi::c_char,
    'a' as i32 as ::core::ffi::c_char,
    'b' as i32 as ::core::ffi::c_char,
    'c' as i32 as ::core::ffi::c_char,
    'd' as i32 as ::core::ffi::c_char,
    'e' as i32 as ::core::ffi::c_char,
    'f' as i32 as ::core::ffi::c_char,
    'g' as i32 as ::core::ffi::c_char,
    'h' as i32 as ::core::ffi::c_char,
    'i' as i32 as ::core::ffi::c_char,
    'j' as i32 as ::core::ffi::c_char,
    'k' as i32 as ::core::ffi::c_char,
    'l' as i32 as ::core::ffi::c_char,
    'm' as i32 as ::core::ffi::c_char,
    'n' as i32 as ::core::ffi::c_char,
    'o' as i32 as ::core::ffi::c_char,
    'p' as i32 as ::core::ffi::c_char,
    'q' as i32 as ::core::ffi::c_char,
    'r' as i32 as ::core::ffi::c_char,
    's' as i32 as ::core::ffi::c_char,
    't' as i32 as ::core::ffi::c_char,
    'u' as i32 as ::core::ffi::c_char,
    'v' as i32 as ::core::ffi::c_char,
    'w' as i32 as ::core::ffi::c_char,
    'x' as i32 as ::core::ffi::c_char,
    'y' as i32 as ::core::ffi::c_char,
    'z' as i32 as ::core::ffi::c_char,
    '0' as i32 as ::core::ffi::c_char,
    '1' as i32 as ::core::ffi::c_char,
    '2' as i32 as ::core::ffi::c_char,
    '3' as i32 as ::core::ffi::c_char,
    '4' as i32 as ::core::ffi::c_char,
    '5' as i32 as ::core::ffi::c_char,
    '6' as i32 as ::core::ffi::c_char,
    '7' as i32 as ::core::ffi::c_char,
    '8' as i32 as ::core::ffi::c_char,
    '9' as i32 as ::core::ffi::c_char,
    '+' as i32 as ::core::ffi::c_char,
    '/' as i32 as ::core::ffi::c_char,
    '\0' as i32 as ::core::ffi::c_char,
];
static mut base64_pad: ::core::ffi::c_char = '=' as i32 as ::core::ffi::c_char;
static mut base64_reverse_table: [::core::ffi::c_short; 256] = [
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    62 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    63 as ::core::ffi::c_int as ::core::ffi::c_short,
    52 as ::core::ffi::c_int as ::core::ffi::c_short,
    53 as ::core::ffi::c_int as ::core::ffi::c_short,
    54 as ::core::ffi::c_int as ::core::ffi::c_short,
    55 as ::core::ffi::c_int as ::core::ffi::c_short,
    56 as ::core::ffi::c_int as ::core::ffi::c_short,
    57 as ::core::ffi::c_int as ::core::ffi::c_short,
    58 as ::core::ffi::c_int as ::core::ffi::c_short,
    59 as ::core::ffi::c_int as ::core::ffi::c_short,
    60 as ::core::ffi::c_int as ::core::ffi::c_short,
    61 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    0 as ::core::ffi::c_int as ::core::ffi::c_short,
    1 as ::core::ffi::c_int as ::core::ffi::c_short,
    2 as ::core::ffi::c_int as ::core::ffi::c_short,
    3 as ::core::ffi::c_int as ::core::ffi::c_short,
    4 as ::core::ffi::c_int as ::core::ffi::c_short,
    5 as ::core::ffi::c_int as ::core::ffi::c_short,
    6 as ::core::ffi::c_int as ::core::ffi::c_short,
    7 as ::core::ffi::c_int as ::core::ffi::c_short,
    8 as ::core::ffi::c_int as ::core::ffi::c_short,
    9 as ::core::ffi::c_int as ::core::ffi::c_short,
    10 as ::core::ffi::c_int as ::core::ffi::c_short,
    11 as ::core::ffi::c_int as ::core::ffi::c_short,
    12 as ::core::ffi::c_int as ::core::ffi::c_short,
    13 as ::core::ffi::c_int as ::core::ffi::c_short,
    14 as ::core::ffi::c_int as ::core::ffi::c_short,
    15 as ::core::ffi::c_int as ::core::ffi::c_short,
    16 as ::core::ffi::c_int as ::core::ffi::c_short,
    17 as ::core::ffi::c_int as ::core::ffi::c_short,
    18 as ::core::ffi::c_int as ::core::ffi::c_short,
    19 as ::core::ffi::c_int as ::core::ffi::c_short,
    20 as ::core::ffi::c_int as ::core::ffi::c_short,
    21 as ::core::ffi::c_int as ::core::ffi::c_short,
    22 as ::core::ffi::c_int as ::core::ffi::c_short,
    23 as ::core::ffi::c_int as ::core::ffi::c_short,
    24 as ::core::ffi::c_int as ::core::ffi::c_short,
    25 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    26 as ::core::ffi::c_int as ::core::ffi::c_short,
    27 as ::core::ffi::c_int as ::core::ffi::c_short,
    28 as ::core::ffi::c_int as ::core::ffi::c_short,
    29 as ::core::ffi::c_int as ::core::ffi::c_short,
    30 as ::core::ffi::c_int as ::core::ffi::c_short,
    31 as ::core::ffi::c_int as ::core::ffi::c_short,
    32 as ::core::ffi::c_int as ::core::ffi::c_short,
    33 as ::core::ffi::c_int as ::core::ffi::c_short,
    34 as ::core::ffi::c_int as ::core::ffi::c_short,
    35 as ::core::ffi::c_int as ::core::ffi::c_short,
    36 as ::core::ffi::c_int as ::core::ffi::c_short,
    37 as ::core::ffi::c_int as ::core::ffi::c_short,
    38 as ::core::ffi::c_int as ::core::ffi::c_short,
    39 as ::core::ffi::c_int as ::core::ffi::c_short,
    40 as ::core::ffi::c_int as ::core::ffi::c_short,
    41 as ::core::ffi::c_int as ::core::ffi::c_short,
    42 as ::core::ffi::c_int as ::core::ffi::c_short,
    43 as ::core::ffi::c_int as ::core::ffi::c_short,
    44 as ::core::ffi::c_int as ::core::ffi::c_short,
    45 as ::core::ffi::c_int as ::core::ffi::c_short,
    46 as ::core::ffi::c_int as ::core::ffi::c_short,
    47 as ::core::ffi::c_int as ::core::ffi::c_short,
    48 as ::core::ffi::c_int as ::core::ffi::c_short,
    49 as ::core::ffi::c_int as ::core::ffi::c_short,
    50 as ::core::ffi::c_int as ::core::ffi::c_short,
    51 as ::core::ffi::c_int as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
    -(2 as ::core::ffi::c_int) as ::core::ffi::c_short,
];
unsafe extern "C" fn xdebug_base64_encode_impl(
    mut in_0: *const ::core::ffi::c_uchar,
    mut inl: size_t,
    mut out: *mut ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    while inl > 2 as size_t {
        let fresh0 = out;
        out = out.offset(1);
        *fresh0 = base64_table[(*in_0.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_uchar;
        let fresh1 = out;
        out = out.offset(1);
        *fresh1 = base64_table[(((*in_0.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int)
            + (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                >> 4 as ::core::ffi::c_int)) as usize] as ::core::ffi::c_uchar;
        let fresh2 = out;
        out = out.offset(1);
        *fresh2 = base64_table[(((*in_0.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            << 2 as ::core::ffi::c_int)
            + (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                >> 6 as ::core::ffi::c_int)) as usize] as ::core::ffi::c_uchar;
        let fresh3 = out;
        out = out.offset(1);
        *fresh3 = base64_table[(*in_0.offset(2 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_uchar;
        in_0 = in_0.offset(3 as ::core::ffi::c_int as isize);
        inl = inl.wrapping_sub(3 as size_t);
    }
    if php_zend_type_core::value_is_nonzero(inl) {
        let fresh4 = out;
        out = out.offset(1);
        *fresh4 = base64_table[(*in_0.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_uchar;
        if inl > 1 as size_t {
            let fresh5 = out;
            out = out.offset(1);
            *fresh5 = base64_table[(((*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int)
                << 4 as ::core::ffi::c_int)
                + (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    >> 4 as ::core::ffi::c_int)) as usize] as ::core::ffi::c_uchar;
            let fresh6 = out;
            out = out.offset(1);
            *fresh6 = base64_table[((*in_0.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                << 2 as ::core::ffi::c_int) as usize] as ::core::ffi::c_uchar;
            let fresh7 = out;
            out = out.offset(1);
            *fresh7 = base64_pad as ::core::ffi::c_uchar;
        } else {
            let fresh8 = out;
            out = out.offset(1);
            *fresh8 = base64_table[((*in_0.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int)
                << 4 as ::core::ffi::c_int) as usize] as ::core::ffi::c_uchar;
            let fresh9 = out;
            out = out.offset(1);
            *fresh9 = base64_pad as ::core::ffi::c_uchar;
            let fresh10 = out;
            out = out.offset(1);
            *fresh10 = base64_pad as ::core::ffi::c_uchar;
        }
    }
    *out = '\0' as i32 as ::core::ffi::c_uchar;
    return out;
}
unsafe extern "C" fn xdebug_base64_decode_impl(
    mut in_0: *const ::core::ffi::c_uchar,
    mut inl: size_t,
    mut out: *mut ::core::ffi::c_uchar,
    mut outl: *mut size_t,
    mut strict: zend_bool,
) -> bool {
    let mut current_block: u64;
    let mut ch: ::core::ffi::c_int = 0;
    let mut i: size_t = 0 as size_t;
    let mut padding: size_t = 0 as size_t;
    let mut j: size_t = *outl;
    loop {
        let fresh11 = inl;
        inl = inl.wrapping_sub(1);
        if !(php_zend_type_core::value_is_positive(fresh11)) {
            current_block = 26972500619410423;
            break;
        }
        let fresh12 = in_0;
        in_0 = in_0.offset(1);
        ch = *fresh12 as ::core::ffi::c_int;
        if ch == base64_pad as ::core::ffi::c_int {
            padding = padding.wrapping_add(1);
        } else {
            ch = base64_reverse_table[ch as usize] as ::core::ffi::c_int;
            if !strict {
                if ch < 0 as ::core::ffi::c_int {
                    continue;
                }
            } else {
                if ch == -(1 as ::core::ffi::c_int) {
                    continue;
                }
                if ch == -(2 as ::core::ffi::c_int) || php_zend_type_core::value_is_nonzero(padding) {
                    current_block = 5777013279197523121;
                    break;
                }
            }
            match i.wrapping_rem(4 as size_t) {
                0 => {
                    *out.offset(j as isize) = (ch << 2 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                }
                1 => {
                    let fresh13 = j;
                    j = j.wrapping_add(1);
                    let ref mut fresh14 = *out.offset(fresh13 as isize);
                    *fresh14 = (*fresh14 as ::core::ffi::c_int
                        | ch >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                    *out.offset(j as isize) = ((ch & 0xf as ::core::ffi::c_int)
                        << 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                }
                2 => {
                    let fresh15 = j;
                    j = j.wrapping_add(1);
                    let ref mut fresh16 = *out.offset(fresh15 as isize);
                    *fresh16 = (*fresh16 as ::core::ffi::c_int
                        | ch >> 2 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                    *out.offset(j as isize) = ((ch & 0x3 as ::core::ffi::c_int)
                        << 6 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                }
                3 => {
                    let fresh17 = j;
                    j = j.wrapping_add(1);
                    let ref mut fresh18 = *out.offset(fresh17 as isize);
                    *fresh18 = (*fresh18 as ::core::ffi::c_int | ch)
                        as ::core::ffi::c_uchar;
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }
    match current_block {
        26972500619410423 => {
            if !(php_zend_type_core::value_is_nonzero(strict as ::core::ffi::c_int)
                && i.wrapping_rem(4 as size_t) == 1 as size_t)
            {
                if !(php_zend_type_core::value_is_nonzero(strict as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(padding)
                    && (padding > 2 as size_t
                        || i.wrapping_add(padding).wrapping_rem(4 as size_t)
                            != 0 as size_t))
                {
                    *outl = j;
                    *out.offset(j as isize) = '\0' as i32 as ::core::ffi::c_uchar;
                    return true_0 != 0;
                }
            }
        }
        _ => {}
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base64_encode(
    mut data: *mut ::core::ffi::c_uchar,
    mut data_len: size_t,
    mut new_len: *mut size_t,
) -> *mut ::core::ffi::c_uchar {
    let mut retval: *mut ::core::ffi::c_uchar = malloc(
        data_len
            .wrapping_add(2 as size_t)
            .wrapping_div(3 as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(
                (4 as size_t)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    ),
            ),
    ) as *mut ::core::ffi::c_uchar;
    let mut end: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    end = xdebug_base64_encode_impl(data, data_len, retval);
    *new_len = end.offset_from(retval) as ::core::ffi::c_long as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base64_decode(
    mut data: *mut ::core::ffi::c_uchar,
    mut data_len: size_t,
    mut new_len: *mut size_t,
) -> *mut ::core::ffi::c_uchar {
    let mut ok: bool = false;
    let mut retval: *mut ::core::ffi::c_uchar = malloc(
        data_len.wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_uchar;
    ok = xdebug_base64_decode_impl(data, data_len, retval, new_len, true_0 != 0);
    if !ok {
        free(retval as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_addslashes(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut current_block: u64;
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut source: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut offset: size_t = 0;
    let mut new_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return zend_empty_string as *mut zend_string;
    }
    source = &raw mut (*str).val as *mut ::core::ffi::c_char;
    end = source.offset((*str).len as isize);
    loop {
        if !(source < end) {
            current_block = 3640593987805443782;
            break;
        }
        match *source as ::core::ffi::c_int {
            0 | 39 | 34 | 92 => {
                current_block = 11592840941412440118;
                break;
            }
            _ => {}
        }
        source = source.offset(1);
    }
    match current_block {
        3640593987805443782 => {
            return zend_string_copy(str as *mut zend_string) as *mut zend_string;
        }
        _ => {
            offset = source.offset_from(&raw mut (*str).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t;
            new_str = zend_string_safe_alloc(
                2 as size_t,
                (*str).len.wrapping_sub(offset),
                offset,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            memcpy(
                &raw mut (*new_str).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                offset,
            );
            target = (&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                .offset(offset as isize);
            while source < end {
                let mut current_block_14: u64;
                match *source as ::core::ffi::c_int {
                    0 => {
                        let fresh19 = target;
                        target = target.offset(1);
                        *fresh19 = '\\' as i32 as ::core::ffi::c_char;
                        let fresh20 = target;
                        target = target.offset(1);
                        *fresh20 = '0' as i32 as ::core::ffi::c_char;
                        current_block_14 = 13797916685926291137;
                    }
                    39 | 34 | 92 => {
                        let fresh21 = target;
                        target = target.offset(1);
                        *fresh21 = '\\' as i32 as ::core::ffi::c_char;
                        current_block_14 = 2825207153482512904;
                    }
                    _ => {
                        current_block_14 = 2825207153482512904;
                    }
                }
                match current_block_14 {
                    2825207153482512904 => {
                        let fresh22 = target;
                        target = target.offset(1);
                        *fresh22 = *source;
                    }
                    _ => {}
                }
                source = source.offset(1);
            }
            *target = '\0' as i32 as ::core::ffi::c_char;
            if (*new_str)
                .len
                .wrapping_sub(
                    target
                        .offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t,
                ) > 16 as size_t
            {
                new_str = zend_string_truncate(
                    new_str as *mut zend_string,
                    target
                        .offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            } else {
                (*new_str).len = target
                    .offset_from(&raw mut (*new_str).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as size_t;
            }
            return new_str;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_pid() -> zend_ulong {
    return getpid() as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_setcookie(
    mut name: *const ::core::ffi::c_char,
    mut name_len: ::core::ffi::c_int,
    mut value: *mut ::core::ffi::c_char,
    mut value_len: ::core::ffi::c_int,
    mut expires: time_t,
    mut path: *const ::core::ffi::c_char,
    mut path_len: ::core::ffi::c_int,
    mut domain: *const ::core::ffi::c_char,
    mut domain_len: ::core::ffi::c_int,
    mut secure: ::core::ffi::c_int,
    mut url_encode: ::core::ffi::c_int,
    mut httponly: ::core::ffi::c_int,
) {
    let mut name_s: *mut zend_string = if php_zend_type_core::ptr_is_present(name.is_null()) {
        zend_string_init(name, name_len as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    let mut value_s: *mut zend_string = if php_zend_type_core::ptr_is_present(value.is_null()) {
        zend_string_init(value, value_len as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    let mut path_s: *mut zend_string = if php_zend_type_core::ptr_is_present(path.is_null()) {
        zend_string_init(path, path_len as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    let mut domain_s: *mut zend_string = if php_zend_type_core::ptr_is_present(domain.is_null()) {
        zend_string_init(domain, domain_len as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    let mut samesite_s: *mut zend_string = zend_string_init(
        b"Lax\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    php_setcookie(
        name_s,
        value_s,
        expires,
        path_s,
        domain_s,
        php_zend_type_core::value_is_nonzero(secure),
        php_zend_type_core::value_is_nonzero(httponly),
        samesite_s,
        false_0 != 0,
        php_zend_type_core::value_is_nonzero(url_encode),
    );
    zend_string_release(samesite_s as *mut zend_string);
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        zend_string_release(name_s as *mut zend_string);
    } else {};
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        zend_string_release(value_s as *mut zend_string);
    } else {};
    if php_zend_type_core::ptr_is_present(path.is_null()) {
        zend_string_release(path_s as *mut zend_string);
    } else {};
    if php_zend_type_core::ptr_is_present(domain.is_null()) {
        zend_string_release(domain_s as *mut zend_string);
    } else {};
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_compiled_variable_name(
    mut op_array: *mut zend_op_array,
    mut var: uint32_t,
    mut cv_len: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut cv: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    cv = zend_get_compiled_variable_name(op_array, var);
    *cv_len = (*cv).len as ::core::ffi::c_int;
    return &raw mut (*cv).val as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_zend_hash_is_recursive(
    mut ht: *mut HashTable,
) -> zend_bool {
    return php_zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), GC_PROTECTED as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_zend_hash_apply_protection_begin(
    mut ht: *mut zend_array,
) -> zend_bool {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), GC_PROTECTED as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
        (*ht).gc.u.type_info
            |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                as uint32_t;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_zend_hash_apply_protection_end(
    mut ht: *mut zend_array,
) -> zend_bool {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), GC_PROTECTED as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*ht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
        (*ht).gc.u.type_info
            &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
    }
    return 1 as ::core::ffi::c_int != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
