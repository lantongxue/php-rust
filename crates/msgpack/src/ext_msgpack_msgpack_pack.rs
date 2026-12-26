#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_array_count(ht: *mut HashTable) -> uint32_t;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    static mut executor_globals: zend_executor_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    static mut php_ce_incomplete_class: *mut zend_class_entry;
    fn php_lookup_class_name(object: *mut zend_object) -> *mut zend_string;
    static mut msgpack_globals: zend_msgpack_globals;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int16_t = __int16_t;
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
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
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
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_msgpack_globals {
    pub error_display: zend_bool,
    pub php_only: zend_bool,
    pub assoc: zend_bool,
    pub illegal_key_insert: zend_bool,
    pub use_str8_serialization: zend_bool,
    pub force_f32: zend_bool,
    pub serialize: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub var_hash: *mut ::core::ffi::c_void,
    pub level: ::core::ffi::c_uint,
}
pub type zend_msgpack_globals = _zend_msgpack_globals;
pub type msgpack_serialize_data_t = *mut HashTable;
pub type msgpack_serialize_type = ::core::ffi::c_uint;
pub const MSGPACK_SERIALIZE_TYPE_ENUM: msgpack_serialize_type = 6;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT_REFERENCE: msgpack_serialize_type = 5;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT: msgpack_serialize_type = 4;
pub const MSGPACK_SERIALIZE_TYPE_CUSTOM_OBJECT: msgpack_serialize_type = 3;
pub const MSGPACK_SERIALIZE_TYPE_RECURSIVE: msgpack_serialize_type = 2;
pub const MSGPACK_SERIALIZE_TYPE_REFERENCE: msgpack_serialize_type = 1;
pub const MSGPACK_SERIALIZE_TYPE_NONE: msgpack_serialize_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub f: ::core::ffi::c_double,
    pub i: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub f: ::core::ffi::c_float,
    pub i: uint32_t,
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong
        & 0xff00000000000000 as ::core::ffi::c_ulonglong) >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong
            & 0xff000000000000 as ::core::ffi::c_ulonglong) >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong
            & 0xff0000000000 as ::core::ffi::c_ulonglong) >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_0_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
) {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        return 1 as ::core::ffi::c_int != 0;
    }
    if (*array).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return 1 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if !str_idx.is_null()
                    || {
                        let fresh1 = expected_idx;
                        expected_idx = expected_idx.wrapping_add(1);
                        num_idx != fresh1
                    }
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _p = _p.offset(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as zend_ulong) as ::core::ffi::c_char
            as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
        num = num.wrapping_div(10 as zend_ulong);
        if !(num > 0 as zend_ulong) {
            break;
        }
    }
    return buf;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    if num < 0 as zend_long {
        let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
            buf,
            (!(num as zend_ulong)).wrapping_add(1 as zend_ulong),
        );
        result = result.offset(-1);
        *result = '-' as i32 as ::core::ffi::c_char;
        return result;
    } else {
        return zend_print_ulong_to_buf(buf, num as zend_ulong)
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if (*str).s.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 13022303758559712328;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 13022303758559712328;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        13022303758559712328 => {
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
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
pub const INCOMPLETE_CLASS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<
        [u8; 23],
        [::core::ffi::c_char; 23],
    >(*b"__PHP_Incomplete_Class\0")
};
pub const MAGIC_MEMBER: [::core::ffi::c_char; 28] = unsafe {
    ::core::mem::transmute::<
        [u8; 28],
        [::core::ffi::c_char; 28],
    >(*b"__PHP_Incomplete_Class_Name\0")
};
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
}
#[inline]
unsafe extern "C" fn msgpack_var_add(
    mut var_hash: *mut HashTable,
    mut var: *mut zval,
    mut var_old: *mut zend_long,
) -> ::core::ffi::c_int {
    let mut len: uint32_t = 0;
    let mut id: [::core::ffi::c_char; 32] = [0; 32];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut var_noref: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut var_exists: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zval_get_type(var) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        var_noref = &raw mut (*(*var).value.ref_0).val as *mut zval;
    } else {
        var_noref = var;
    }
    if zval_get_type(var_noref) as ::core::ffi::c_int == IS_OBJECT
        && !(*(*var_noref).value.obj).ce.is_null()
    {
        p = zend_print_long_to_buf(
            (&raw mut id as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            (((*(*var_noref).value.obj).ce as size_t) << 5 as ::core::ffi::c_int
                | (*(*var_noref).value.obj).ce as size_t
                    >> (::core::mem::size_of::<::core::ffi::c_long>() as usize)
                        .wrapping_mul(8 as usize)
                        .wrapping_sub(5 as usize))
                .wrapping_add(
                    (*(*var_noref).value.obj).handle as ::core::ffi::c_long as size_t,
                ) as zend_long,
        );
        len = (&raw mut id as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(p) as ::core::ffi::c_long as uint32_t;
    } else if zval_get_type(var_noref) as ::core::ffi::c_int == IS_ARRAY {
        p = zend_print_long_to_buf(
            (&raw mut id as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            var_noref as zend_long,
        );
        len = (&raw mut id as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(p) as ::core::ffi::c_long as uint32_t;
    } else {
        return 0 as ::core::ffi::c_int
    }
    if !var_old.is_null()
        && {
            var_exists = zend_hash_str_find(var_hash, p, len as size_t) as *mut zval;
            !var_exists.is_null()
        }
    {
        *var_old = (*var_exists).value.lval;
        if !(zval_get_type(var) as ::core::ffi::c_int == IS_REFERENCE) {
            let mut __z: *mut zval = &raw mut zv;
            (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            zend_hash_next_index_insert(var_hash, &raw mut zv);
        }
        return 0 as ::core::ffi::c_int;
    }
    let mut __z_0: *mut zval = &raw mut zv;
    (*__z_0).value.lval = zend_hash_num_elements(var_hash).wrapping_add(1 as uint32_t)
        as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    zend_hash_str_add(var_hash, p, len as size_t, &raw mut zv);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_serialize_var_init(
    mut var_hash: *mut msgpack_serialize_data_t,
) {
    let mut var_hash_ptr: *mut *mut HashTable = var_hash as *mut *mut HashTable;
    if msgpack_globals.serialize.level != 0 {
        *var_hash_ptr = msgpack_globals.serialize.var_hash as *mut HashTable;
    } else {
        *var_hash_ptr = (if 0 != 0 {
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
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            *var_hash_ptr,
            10 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        msgpack_globals.serialize.var_hash = *var_hash_ptr as *mut ::core::ffi::c_void;
    }
    msgpack_globals.serialize.level = msgpack_globals.serialize.level.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_serialize_var_destroy(
    mut var_hash: *mut msgpack_serialize_data_t,
) {
    let mut var_hash_ptr: *mut *mut HashTable = var_hash as *mut *mut HashTable;
    msgpack_globals.serialize.level = msgpack_globals.serialize.level.wrapping_sub(1);
    if msgpack_globals.serialize.level == 0 {
        zend_hash_destroy(*var_hash_ptr);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(*var_hash_ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    *var_hash_ptr as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    *var_hash_ptr as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(*var_hash_ptr as *mut ::core::ffi::c_void);
        }
    }
}
#[inline]
unsafe extern "C" fn msgpack_serialize_string(
    mut buf: *mut smart_str,
    mut str: *mut ::core::ffi::c_char,
    mut len: size_t,
) {
    if msgpack_globals.use_str8_serialization {
        msgpack_pack_str(buf, len);
        msgpack_pack_str_body(buf, str as *const ::core::ffi::c_void, len);
    } else {
        msgpack_pack_v4raw(buf, len);
        msgpack_pack_v4raw_body(buf, str as *const ::core::ffi::c_void, len);
    };
}
#[inline]
unsafe extern "C" fn msgpack_serialize_class(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut retval_ptr: *mut zval,
    mut var_hash: *mut HashTable,
    mut class_name: *mut ::core::ffi::c_char,
    mut name_len: uint32_t,
    mut incomplete_class: zend_bool,
) {
    let mut count: uint32_t = 0;
    let mut ht: *mut HashTable = if zval_get_type(retval_ptr) as ::core::ffi::c_int
        == IS_ARRAY
    {
        (*retval_ptr).value.arr as *mut HashTable
    } else if zval_get_type(retval_ptr) as ::core::ffi::c_int == IS_OBJECT {
        (*(*(*retval_ptr).value.obj).handlers)
            .get_properties
            .expect(
                "non-null function pointer",
            )((*retval_ptr).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<HashTable>()
    };
    count = zend_hash_num_elements(ht);
    if incomplete_class {
        count = count.wrapping_sub(1);
    }
    if count > 0 as uint32_t {
        let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        msgpack_pack_map(buf, count.wrapping_add(1 as uint32_t) as size_t);
        msgpack_pack_nil(buf);
        msgpack_serialize_string(buf, class_name, name_len as size_t);
        let mut __ht: *const HashTable = ht;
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
        let mut current_block_66: u64;
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z;
            if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key_str = __key;
                value = _z;
                if !(incomplete_class as ::core::ffi::c_int != 0
                    && strcmp(
                        &raw mut (*key_str).val as *mut ::core::ffi::c_char,
                        MAGIC_MEMBER.as_ptr(),
                    ) == 0 as ::core::ffi::c_int)
                {
                    if !executor_globals.exception.is_null() {
                        return;
                    }
                    if zval_get_type(value) as ::core::ffi::c_int != IS_STRING {
                        if (zval_get_type(value) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            value = &raw mut (*(*value).value.ref_0).val as *mut zval;
                        }
                        if zval_get_type(value) as ::core::ffi::c_int != IS_STRING {
                            if msgpack_globals.error_display {
                                zend_error(
                                    E_NOTICE,
                                    b"[msgpack] (%s) __sleep should return an array only containing the names of instance-variables to serialize\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    b"msgpack_serialize_class\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                            current_block_66 = 17965632435239708295;
                        } else {
                            current_block_66 = 9007357115414505193;
                        }
                    } else {
                        current_block_66 = 9007357115414505193;
                    }
                    match current_block_66 {
                        17965632435239708295 => {}
                        _ => {
                            data = zend_hash_find(
                                (*(*(*val).value.obj).handlers)
                                    .get_properties
                                    .expect(
                                        "non-null function pointer",
                                    )((*val).value.obj as *mut zend_object),
                                (*value).value.str_0 as *mut zend_string,
                            ) as *mut zval;
                            if !data.is_null() {
                                msgpack_serialize_string(
                                    buf,
                                    &raw mut (*(*value).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    (*(*value).value.str_0).len,
                                );
                                msgpack_serialize_zval(buf, data, var_hash);
                            } else {
                                let mut nval: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                let mut ce: *mut zend_class_entry = (*(*val).value.obj).ce
                                    as *mut zend_class_entry;
                                nval.u1.type_info = IS_NULL as uint32_t;
                                if !ce.is_null() {
                                    let mut priv_name: *mut zend_string = ::core::ptr::null_mut::<
                                        zend_string,
                                    >();
                                    let mut prot_name: *mut zend_string = ::core::ptr::null_mut::<
                                        zend_string,
                                    >();
                                    priv_name = zend_mangle_property_name(
                                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                        (*(*ce).name).len,
                                        &raw mut (*(*value).value.str_0).val
                                            as *mut ::core::ffi::c_char,
                                        (*(*value).value.str_0).len,
                                        (*ce).type_0 as ::core::ffi::c_int & ZEND_INTERNAL_CLASS
                                            != 0,
                                    );
                                    data = zend_hash_find(
                                        (*(*(*val).value.obj).handlers)
                                            .get_properties
                                            .expect(
                                                "non-null function pointer",
                                            )((*val).value.obj as *mut zend_object),
                                        priv_name as *mut zend_string,
                                    ) as *mut zval;
                                    if !data.is_null() {
                                        msgpack_serialize_string(
                                            buf,
                                            &raw mut (*priv_name).val as *mut ::core::ffi::c_char,
                                            (*priv_name).len,
                                        );
                                        if (*ce).type_0 as ::core::ffi::c_int
                                            & 1 as ::core::ffi::c_int != 0
                                        {
                                            free(priv_name as *mut ::core::ffi::c_void);
                                        } else {
                                            _efree(priv_name as *mut ::core::ffi::c_void);
                                        };
                                        msgpack_serialize_zval(buf, data, var_hash);
                                    } else {
                                        if (*ce).type_0 as ::core::ffi::c_int
                                            & 1 as ::core::ffi::c_int != 0
                                        {
                                            free(priv_name as *mut ::core::ffi::c_void);
                                        } else {
                                            _efree(priv_name as *mut ::core::ffi::c_void);
                                        };
                                        prot_name = zend_mangle_property_name(
                                            b"*\0" as *const u8 as *const ::core::ffi::c_char,
                                            1 as size_t,
                                            &raw mut (*(*value).value.str_0).val
                                                as *mut ::core::ffi::c_char,
                                            (*(*value).value.str_0).len,
                                            (*ce).type_0 as ::core::ffi::c_int & ZEND_INTERNAL_CLASS
                                                != 0,
                                        );
                                        data = zend_hash_find(
                                            (*(*(*val).value.obj).handlers)
                                                .get_properties
                                                .expect(
                                                    "non-null function pointer",
                                                )((*val).value.obj as *mut zend_object),
                                            prot_name as *mut zend_string,
                                        ) as *mut zval;
                                        if !data.is_null() {
                                            msgpack_serialize_string(
                                                buf,
                                                &raw mut (*prot_name).val as *mut ::core::ffi::c_char,
                                                (*prot_name).len,
                                            );
                                            if (*ce).type_0 as ::core::ffi::c_int
                                                & 1 as ::core::ffi::c_int != 0
                                            {
                                                free(prot_name as *mut ::core::ffi::c_void);
                                            } else {
                                                _efree(prot_name as *mut ::core::ffi::c_void);
                                            };
                                            msgpack_serialize_zval(buf, data, var_hash);
                                        } else {
                                            if (*ce).type_0 as ::core::ffi::c_int
                                                & 1 as ::core::ffi::c_int != 0
                                            {
                                                free(prot_name as *mut ::core::ffi::c_void);
                                            } else {
                                                _efree(prot_name as *mut ::core::ffi::c_void);
                                            };
                                            if msgpack_globals.error_display {
                                                zend_error(
                                                    E_NOTICE,
                                                    b"[msgpack] (%s) \"%s\" returned as member variable from __sleep() but does not exist\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    b"msgpack_serialize_class\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut (*(*value).value.str_0).val
                                                        as *mut ::core::ffi::c_char,
                                                );
                                            }
                                            msgpack_serialize_string(
                                                buf,
                                                &raw mut (*(*value).value.str_0).val
                                                    as *mut ::core::ffi::c_char,
                                                (*(*value).value.str_0).len,
                                            );
                                            msgpack_serialize_zval(buf, &raw mut nval, var_hash);
                                        }
                                    }
                                } else {
                                    msgpack_serialize_string(
                                        buf,
                                        &raw mut (*(*value).value.str_0).val
                                            as *mut ::core::ffi::c_char,
                                        (*(*value).value.str_0).len,
                                    );
                                    msgpack_serialize_zval(buf, &raw mut nval, var_hash);
                                }
                            }
                        }
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
}
#[inline]
unsafe extern "C" fn msgpack_serialize_array(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut var_hash: *mut HashTable,
    mut object: zend_bool,
    mut class_name: *mut ::core::ffi::c_char,
    mut name_len: uint32_t,
    mut incomplete_class: zend_bool,
) {
    let mut n: uint32_t = 0;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut hash: zend_bool = 1 as ::core::ffi::c_int != 0;
    let mut is_ref: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut free_ht: zend_bool = 0 as ::core::ffi::c_int != 0;
    if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        is_ref = 1 as ::core::ffi::c_int != 0;
        val = &raw mut (*(*val).value.ref_0).val as *mut zval;
    }
    if object {
        if (*(*(*val).value.obj).handlers).get_properties_for.is_some() {
            ht = (*(*(*val).value.obj).handlers)
                .get_properties_for
                .expect(
                    "non-null function pointer",
                )((*val).value.obj as *mut zend_object, ZEND_PROP_PURPOSE_ARRAY_CAST)
                as *mut HashTable;
            free_ht = 1 as ::core::ffi::c_int != 0;
        } else {
            ht = (*(*(*val).value.obj).handlers)
                .get_properties
                .expect(
                    "non-null function pointer",
                )((*val).value.obj as *mut zend_object);
        }
    } else {
        ht = (*val).value.arr as *mut HashTable;
    }
    if !ht.is_null() {
        n = zend_array_count(ht);
    } else {
        n = 0 as uint32_t;
    }
    if n > 0 as uint32_t && incomplete_class as ::core::ffi::c_int != 0 {
        n = n.wrapping_sub(1);
    }
    if object {
        if !msgpack_globals.assoc
            && (!msgpack_globals.php_only
                || strcmp(
                    class_name,
                    b"stdClass\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0)
        {
            msgpack_pack_map(buf, n as size_t);
        } else if msgpack_globals.php_only {
            if is_ref {
                msgpack_pack_map(buf, n.wrapping_add(2 as uint32_t) as size_t);
                msgpack_pack_nil(buf);
                msgpack_pack_long(
                    buf,
                    MSGPACK_SERIALIZE_TYPE_REFERENCE as ::core::ffi::c_int
                        as ::core::ffi::c_long,
                );
            } else {
                msgpack_pack_map(buf, n.wrapping_add(1 as uint32_t) as size_t);
            }
            msgpack_pack_nil(buf);
            msgpack_serialize_string(buf, class_name, name_len as size_t);
        } else {
            hash = 0 as ::core::ffi::c_int != 0;
            msgpack_pack_array(buf, n as size_t);
        }
    } else if n == 0 as uint32_t {
        hash = 0 as ::core::ffi::c_int != 0;
        msgpack_pack_array(buf, n as size_t);
    } else if is_ref as ::core::ffi::c_int != 0
        && msgpack_globals.php_only as ::core::ffi::c_int != 0
    {
        msgpack_pack_map(buf, n.wrapping_add(1 as uint32_t) as size_t);
        msgpack_pack_nil(buf);
        msgpack_pack_long(
            buf,
            MSGPACK_SERIALIZE_TYPE_REFERENCE as ::core::ffi::c_int as ::core::ffi::c_long,
        );
    } else if zend_array_is_list((*val).value.arr) {
        hash = 0 as ::core::ffi::c_int != 0;
        msgpack_pack_array(buf, n as size_t);
    } else {
        msgpack_pack_map(buf, n as size_t);
    }
    if n > 0 as uint32_t {
        if object as ::core::ffi::c_int != 0 || hash as ::core::ffi::c_int != 0 {
            let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut key_long: zend_ulong = 0;
            let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut value_noref: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = ht;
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
            while _count > 0 as uint32_t {
                let mut _z: *mut zval = __z;
                if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    __z = __z.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z as *mut Bucket;
                    __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                        as *mut zval;
                    __h = (*_p).h;
                    __key = (*_p).key as *mut zend_string;
                    if 1 as ::core::ffi::c_int != 0
                        && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z = (*_z).value.zv as *mut zval;
                    }
                }
                if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    key_long = __h;
                    key_str = __key;
                    value = _z;
                    if !(!key_str.is_null()
                        && incomplete_class as ::core::ffi::c_int != 0
                        && strcmp(
                            &raw mut (*key_str).val as *mut ::core::ffi::c_char,
                            MAGIC_MEMBER.as_ptr(),
                        ) == 0 as ::core::ffi::c_int)
                    {
                        if !executor_globals.exception.is_null() {
                            break;
                        }
                        if !key_str.is_null() && hash as ::core::ffi::c_int != 0 {
                            msgpack_serialize_string(
                                buf,
                                &raw mut (*key_str).val as *mut ::core::ffi::c_char,
                                (*key_str).len,
                            );
                        } else if hash {
                            msgpack_pack_long(buf, key_long as ::core::ffi::c_long);
                        }
                        if zval_get_type(value) as ::core::ffi::c_int == IS_REFERENCE {
                            value_noref = &raw mut (*(*value).value.ref_0).val
                                as *mut zval;
                        } else {
                            value_noref = value;
                        }
                        if zval_get_type(value_noref) as ::core::ffi::c_int == IS_ARRAY
                            && zval_gc_flags(
                                (*(*value_noref).value.counted).gc.u.type_info,
                            ) & GC_PROTECTED as uint32_t != 0
                        {
                            if msgpack_globals.php_only {
                                msgpack_serialize_zval(buf, value, var_hash);
                            } else {
                                msgpack_pack_nil(buf);
                            }
                        } else {
                            if zval_get_type(value_noref) as ::core::ffi::c_int
                                == IS_ARRAY
                                && (*value_noref).u1.v.type_flags as ::core::ffi::c_int
                                    != 0 as ::core::ffi::c_int
                            {
                                (*(*value_noref).value.counted).gc.u.type_info
                                    |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT) as uint32_t;
                            }
                            msgpack_serialize_zval(buf, value, var_hash);
                            if zval_get_type(value_noref) as ::core::ffi::c_int
                                == IS_ARRAY
                                && (*value_noref).u1.v.type_flags as ::core::ffi::c_int
                                    != 0 as ::core::ffi::c_int
                            {
                                (*(*value_noref).value.counted).gc.u.type_info
                                    &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT) as uint32_t;
                            }
                        }
                    }
                }
                _count = _count.wrapping_sub(1);
            }
        } else {
            let mut i: uint32_t = 0;
            i = 0 as uint32_t;
            while i < n {
                let mut data_noref: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut data: *mut zval = zend_hash_index_find(ht, i as zend_ulong)
                    as *mut zval;
                if data.is_null() {
                    if msgpack_globals.error_display {
                        zend_error(
                            E_WARNING,
                            b"[msgpack] (%s) array index %u is not set\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"msgpack_serialize_array\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                        );
                    }
                    msgpack_pack_nil(buf);
                } else {
                    if !executor_globals.exception.is_null() {
                        break;
                    }
                    if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE {
                        data_noref = &raw mut (*(*data).value.ref_0).val as *mut zval;
                    } else {
                        data_noref = data;
                    }
                    if zval_get_type(data_noref) as ::core::ffi::c_int == IS_ARRAY
                        && zval_gc_flags((*(*data_noref).value.counted).gc.u.type_info)
                            & GC_PROTECTED as uint32_t != 0
                    {
                        if msgpack_globals.php_only {
                            msgpack_serialize_zval(buf, data, var_hash);
                        } else {
                            msgpack_pack_nil(buf);
                        }
                    } else {
                        if zval_get_type(data_noref) as ::core::ffi::c_int == IS_ARRAY
                            && (*data_noref).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                        {
                            (*(*data_noref).value.counted).gc.u.type_info
                                |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        msgpack_serialize_zval(buf, data, var_hash);
                        if zval_get_type(data_noref) as ::core::ffi::c_int == IS_ARRAY
                            && (*data_noref).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                        {
                            (*(*data_noref).value.counted).gc.u.type_info
                                &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
    if free_ht as ::core::ffi::c_int != 0 && !ht.is_null() {
        zend_array_destroy(ht);
    }
}
#[inline]
unsafe extern "C" fn msgpack_serialize_object(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut var_hash: *mut HashTable,
) {
    let mut res: ::core::ffi::c_int = 0;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fname: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val_noref: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut sleep_zstring: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut incomplete_class: bool = 0 as ::core::ffi::c_int != 0;
    if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        val_noref = &raw mut (*(*val).value.ref_0).val as *mut zval;
    } else {
        val_noref = val;
    }
    if (*(*val_noref).value.obj).ce == php_ce_incomplete_class {
        class_name = php_lookup_class_name((*val_noref).value.obj as *mut zend_object);
        if class_name.is_null() {
            class_name = zend_string_init(
                INCOMPLETE_CLASS.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        incomplete_class = 1 as ::core::ffi::c_int != 0;
    } else {
        class_name = zend_string_copy(
            (*(*(*val_noref).value.obj).ce).name as *mut zend_string,
        ) as *mut zend_string;
    }
    if !(*(*val_noref).value.obj).ce.is_null() {
        ce = (*(*val_noref).value.obj).ce as *mut zend_class_entry;
    }
    if !ce.is_null() && (*ce).ce_flags & ZEND_ACC_NOT_SERIALIZABLE as uint32_t != 0 {
        msgpack_pack_nil(buf);
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Serialization of '%s' is not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release_ex(
            class_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        return;
    }
    if !ce.is_null() && (*ce).ce_flags & ZEND_ACC_ENUM as uint32_t != 0 {
        let mut enum_case_name: *mut zval = zend_enum_fetch_case_name(
            (*val_noref).value.obj as *mut zend_object,
        );
        msgpack_pack_map(buf, 2 as size_t);
        msgpack_pack_nil(buf);
        msgpack_pack_long(
            buf,
            MSGPACK_SERIALIZE_TYPE_ENUM as ::core::ffi::c_int as ::core::ffi::c_long,
        );
        msgpack_serialize_string(
            buf,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            (*(*ce).name).len,
        );
        msgpack_serialize_string(
            buf,
            &raw mut (*(*enum_case_name).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*enum_case_name).value.str_0).len,
        );
        zend_string_release_ex(
            class_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        return;
    }
    if !ce.is_null() && !(*ce).__serialize.is_null() {
        let mut retval_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut obj: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut obj;
        let mut _z2: *const zval = val_noref;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        zend_call_known_instance_method_with_0_params(
            (*ce).__serialize as *mut zend_function,
            obj.value.obj as *mut zend_object,
            &raw mut retval_0,
        );
        if executor_globals.exception.is_null() {
            if zval_get_type(&raw mut retval_0) as ::core::ffi::c_int == IS_ARRAY {
                msgpack_pack_map(buf, 2 as size_t);
                msgpack_pack_nil(buf);
                msgpack_serialize_string(
                    buf,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    (*(*ce).name).len,
                );
                msgpack_pack_nil(buf);
                msgpack_serialize_zval(buf, &raw mut retval_0, var_hash);
            } else {
                msgpack_pack_nil(buf);
                zend_type_error(
                    b"%s::__serialize() must return an array\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            }
        } else {
            msgpack_pack_nil(buf);
        }
        zval_ptr_dtor(&raw mut obj);
        zval_ptr_dtor(&raw mut retval_0);
        zend_string_release_ex(
            class_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        return;
    }
    if !ce.is_null() && (*ce).serialize.is_some() {
        let mut serialized_data: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        let mut serialized_length: size_t = 0;
        if (*ce)
            .serialize
            .expect(
                "non-null function pointer",
            )(
            val_noref as *mut zval,
            &raw mut serialized_data,
            &raw mut serialized_length,
            var_hash as *mut zend_serialize_data,
        ) == SUCCESS as ::core::ffi::c_int && executor_globals.exception.is_null()
        {
            msgpack_pack_map(buf, 2 as size_t);
            msgpack_pack_nil(buf);
            msgpack_pack_long(
                buf,
                MSGPACK_SERIALIZE_TYPE_CUSTOM_OBJECT as ::core::ffi::c_int
                    as ::core::ffi::c_long,
            );
            msgpack_serialize_string(
                buf,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                (*(*ce).name).len,
            );
            msgpack_pack_str(buf, serialized_length);
            msgpack_pack_str_body(
                buf,
                serialized_data as *const ::core::ffi::c_void,
                serialized_length,
            );
        } else {
            msgpack_pack_nil(buf);
        }
        if !serialized_data.is_null() {
            _efree(serialized_data as *mut ::core::ffi::c_void);
        }
        zend_string_release_ex(
            class_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        return;
    }
    sleep_zstring = zend_string_init(
        b"__sleep\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut fname;
    let mut __s: *mut zend_string = sleep_zstring;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
        & IS_STR_INTERNED as uint32_t != 0
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    if !incomplete_class && !ce.is_null()
        && zend_hash_exists(
            &raw mut (*ce).function_table,
            sleep_zstring as *mut zend_string,
        ) as ::core::ffi::c_int != 0
    {
        res = _call_user_function_impl(
            val_noref,
            &raw mut fname,
            &raw mut retval,
            0 as uint32_t,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<HashTable>(),
        ) as ::core::ffi::c_int;
        if res == SUCCESS as ::core::ffi::c_int {
            if !executor_globals.exception.is_null() {
                zval_ptr_dtor(&raw mut retval);
                zval_ptr_dtor(&raw mut fname);
                zend_string_release_ex(
                    class_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                return;
            }
            if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_ARRAY {
                msgpack_serialize_class(
                    buf,
                    val_noref,
                    &raw mut retval,
                    var_hash,
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    (*class_name).len as uint32_t,
                    incomplete_class as zend_bool,
                );
            } else {
                if msgpack_globals.error_display {
                    zend_error(
                        E_NOTICE,
                        b"[msgpack] (%s) __sleep should return an array only containing the names of instance-variables to serialize\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"msgpack_serialize_object\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                msgpack_pack_nil(buf);
            }
            zval_ptr_dtor(&raw mut retval);
            zval_ptr_dtor(&raw mut fname);
            zend_string_release_ex(
                class_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return;
        }
    }
    zval_ptr_dtor(&raw mut fname);
    msgpack_serialize_array(
        buf,
        val,
        var_hash,
        1 as ::core::ffi::c_int != 0,
        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
        (*class_name).len as uint32_t,
        incomplete_class as zend_bool,
    );
    zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_serialize_zval(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut var_hash: *mut HashTable,
) {
    let mut val_noref: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut var_already: zend_long = 0;
    if zval_get_type(val) as ::core::ffi::c_int == IS_INDIRECT {
        val = (*val).value.zv as *mut zval;
    }
    if msgpack_globals.php_only as ::core::ffi::c_int != 0 && !var_hash.is_null()
        && msgpack_var_add(var_hash, val, &raw mut var_already) == 0
    {
        if zval_get_type(val) as ::core::ffi::c_int == IS_REFERENCE {
            if zval_get_type(&raw mut (*(*val).value.ref_0).val) as ::core::ffi::c_int
                == IS_ARRAY
            {
                msgpack_pack_map(buf, 2 as size_t);
                msgpack_pack_nil(buf);
                msgpack_pack_long(
                    buf,
                    MSGPACK_SERIALIZE_TYPE_RECURSIVE as ::core::ffi::c_int
                        as ::core::ffi::c_long,
                );
                msgpack_pack_long(buf, 0 as ::core::ffi::c_long);
                msgpack_pack_long(buf, var_already as ::core::ffi::c_long);
                return;
            } else if zval_get_type(&raw mut (*(*val).value.ref_0).val)
                as ::core::ffi::c_int == IS_OBJECT
            {
                msgpack_pack_map(buf, 2 as size_t);
                msgpack_pack_nil(buf);
                msgpack_pack_long(
                    buf,
                    MSGPACK_SERIALIZE_TYPE_OBJECT_REFERENCE as ::core::ffi::c_int
                        as ::core::ffi::c_long,
                );
                msgpack_pack_long(buf, 0 as ::core::ffi::c_long);
                msgpack_pack_long(buf, var_already as ::core::ffi::c_long);
                return;
            }
        } else if zval_get_type(val) as ::core::ffi::c_int == IS_OBJECT {
            msgpack_pack_map(buf, 2 as size_t);
            msgpack_pack_nil(buf);
            msgpack_pack_long(
                buf,
                MSGPACK_SERIALIZE_TYPE_OBJECT as ::core::ffi::c_int
                    as ::core::ffi::c_long,
            );
            msgpack_pack_long(buf, 0 as ::core::ffi::c_long);
            msgpack_pack_long(buf, var_already as ::core::ffi::c_long);
            return;
        }
    }
    if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        val_noref = &raw mut (*(*val).value.ref_0).val as *mut zval;
    } else {
        val_noref = val;
    }
    match zval_get_type(val_noref) as ::core::ffi::c_int {
        IS_UNDEF | IS_NULL => {
            msgpack_pack_nil(buf);
        }
        IS_TRUE => {
            msgpack_pack_true(buf);
        }
        IS_FALSE => {
            msgpack_pack_false(buf);
        }
        IS_LONG => {
            msgpack_pack_long(buf, zval_get_long(val_noref) as ::core::ffi::c_long);
        }
        IS_DOUBLE => {
            if msgpack_globals.force_f32 {
                msgpack_pack_float(buf, (*val_noref).value.dval as ::core::ffi::c_float);
            } else {
                msgpack_pack_double(buf, (*val_noref).value.dval);
            }
        }
        IS_STRING => {
            msgpack_serialize_string(
                buf,
                &raw mut (*(*val_noref).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*val_noref).value.str_0).len,
            );
        }
        IS_ARRAY => {
            msgpack_serialize_array(
                buf,
                val,
                var_hash,
                0 as ::core::ffi::c_int != 0,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as uint32_t,
                0 as ::core::ffi::c_int != 0,
            );
        }
        IS_OBJECT => {
            msgpack_serialize_object(buf, val, var_hash);
        }
        _ => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (%s) type is unsupported, encoded as null\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"msgpack_serialize_zval\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            msgpack_pack_nil(buf);
        }
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_long(
    mut x: *mut smart_str,
    mut d: ::core::ffi::c_long,
) {
    if (d as ::core::ffi::c_longlong)
        < -((1 as ::core::ffi::c_longlong) << 5 as ::core::ffi::c_int)
    {
        if (d as ::core::ffi::c_longlong)
            < -((1 as ::core::ffi::c_longlong) << 15 as ::core::ffi::c_int)
        {
            if (d as ::core::ffi::c_longlong)
                < -((1 as ::core::ffi::c_longlong) << 31 as ::core::ffi::c_int)
            {
                let mut buf: [::core::ffi::c_uchar; 9] = [0; 9];
                buf[0 as ::core::ffi::c_int as usize] = 0xd3 as ::core::ffi::c_uchar;
                let mut val: uint64_t = __bswap_64(d as __uint64_t) as uint64_t;
                memcpy(
                    (&raw mut buf as *mut ::core::ffi::c_uchar)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                    &raw mut val as *const ::core::ffi::c_void,
                    8 as size_t,
                );
                smart_str_appendl(
                    x,
                    &raw mut buf as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
                    9 as size_t,
                );
            } else {
                let mut buf_0: [::core::ffi::c_uchar; 5] = [0; 5];
                buf_0[0 as ::core::ffi::c_int as usize] = 0xd2 as ::core::ffi::c_uchar;
                let mut val_0: uint32_t = __bswap_32(d as int32_t as __uint32_t)
                    as uint32_t;
                memcpy(
                    (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                    &raw mut val_0 as *const ::core::ffi::c_void,
                    4 as size_t,
                );
                smart_str_appendl(
                    x,
                    &raw mut buf_0 as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
                    5 as size_t,
                );
            }
        } else if d
            < -((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                as ::core::ffi::c_long
        {
            let mut buf_1: [::core::ffi::c_uchar; 3] = [0; 3];
            buf_1[0 as ::core::ffi::c_int as usize] = 0xd1 as ::core::ffi::c_uchar;
            let mut val_1: uint16_t = __bswap_16(d as int16_t as __uint16_t) as uint16_t;
            memcpy(
                (&raw mut buf_1 as *mut ::core::ffi::c_uchar)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                &raw mut val_1 as *const ::core::ffi::c_void,
                2 as size_t,
            );
            smart_str_appendl(
                x,
                &raw mut buf_1 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                    as *const ::core::ffi::c_char,
                3 as size_t,
            );
        } else {
            let mut buf_2: [::core::ffi::c_uchar; 2] = [
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                *(&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize),
            ];
            smart_str_appendl(
                x,
                &raw mut buf_2 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                    as *const ::core::ffi::c_char,
                2 as size_t,
            );
        }
    } else if d
        < ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        smart_str_appendl(
            x,
            (&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut uint8_t as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            1 as size_t,
        );
    } else if (d as ::core::ffi::c_longlong)
        < (1 as ::core::ffi::c_longlong) << 16 as ::core::ffi::c_int
    {
        if d
            < ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                as ::core::ffi::c_long
        {
            let mut buf_3: [::core::ffi::c_uchar; 2] = [
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                *(&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize),
            ];
            smart_str_appendl(
                x,
                &raw mut buf_3 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                    as *const ::core::ffi::c_char,
                2 as size_t,
            );
        } else {
            let mut buf_4: [::core::ffi::c_uchar; 3] = [0; 3];
            buf_4[0 as ::core::ffi::c_int as usize] = 0xcd as ::core::ffi::c_uchar;
            let mut val_2: uint16_t = __bswap_16(d as uint16_t) as uint16_t;
            memcpy(
                (&raw mut buf_4 as *mut ::core::ffi::c_uchar)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                &raw mut val_2 as *const ::core::ffi::c_void,
                2 as size_t,
            );
            smart_str_appendl(
                x,
                &raw mut buf_4 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                    as *const ::core::ffi::c_char,
                3 as size_t,
            );
        }
    } else if (d as ::core::ffi::c_longlong)
        < (1 as ::core::ffi::c_longlong) << 32 as ::core::ffi::c_int
    {
        let mut buf_5: [::core::ffi::c_uchar; 5] = [0; 5];
        buf_5[0 as ::core::ffi::c_int as usize] = 0xce as ::core::ffi::c_uchar;
        let mut val_3: uint32_t = __bswap_32(d as uint32_t) as uint32_t;
        memcpy(
            (&raw mut buf_5 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_3 as *const ::core::ffi::c_void,
            4 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_5 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            5 as size_t,
        );
    } else {
        let mut buf_6: [::core::ffi::c_uchar; 9] = [0; 9];
        buf_6[0 as ::core::ffi::c_int as usize] = 0xcf as ::core::ffi::c_uchar;
        let mut val_4: uint64_t = __bswap_64(d as __uint64_t) as uint64_t;
        memcpy(
            (&raw mut buf_6 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_4 as *const ::core::ffi::c_void,
            8 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_6 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            9 as size_t,
        );
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_float(
    mut x: *mut smart_str,
    mut d: ::core::ffi::c_float,
) {
    let mut buf: [::core::ffi::c_uchar; 5] = [0; 5];
    let mut mem: C2RustUnnamed_17 = C2RustUnnamed_17 { f: 0. };
    mem.f = d;
    buf[0 as ::core::ffi::c_int as usize] = 0xca as ::core::ffi::c_uchar;
    let mut val: uint32_t = __bswap_32(mem.i) as uint32_t;
    memcpy(
        (&raw mut buf as *mut ::core::ffi::c_uchar)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_void,
        &raw mut val as *const ::core::ffi::c_void,
        4 as size_t,
    );
    smart_str_appendl(
        x,
        &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
            as *const ::core::ffi::c_char,
        5 as size_t,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_double(
    mut x: *mut smart_str,
    mut d: ::core::ffi::c_double,
) {
    let mut buf: [::core::ffi::c_uchar; 9] = [0; 9];
    let mut mem: C2RustUnnamed_16 = C2RustUnnamed_16 { f: 0. };
    mem.f = d;
    buf[0 as ::core::ffi::c_int as usize] = 0xcb as ::core::ffi::c_uchar;
    let mut val: uint64_t = __bswap_64(mem.i as __uint64_t) as uint64_t;
    memcpy(
        (&raw mut buf as *mut ::core::ffi::c_uchar)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_void,
        &raw mut val as *const ::core::ffi::c_void,
        8 as size_t,
    );
    smart_str_appendl(
        x,
        &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
            as *const ::core::ffi::c_char,
        9 as size_t,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_nil(mut x: *mut smart_str) {
    static mut d: ::core::ffi::c_uchar = 0xc0 as ::core::ffi::c_uchar;
    smart_str_appendl(
        x,
        &raw const d as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
        1 as size_t,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_true(mut x: *mut smart_str) {
    static mut d: ::core::ffi::c_uchar = 0xc3 as ::core::ffi::c_uchar;
    smart_str_appendl(
        x,
        &raw const d as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
        1 as size_t,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_false(mut x: *mut smart_str) {
    static mut d: ::core::ffi::c_uchar = 0xc2 as ::core::ffi::c_uchar;
    smart_str_appendl(
        x,
        &raw const d as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
        1 as size_t,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_array(mut x: *mut smart_str, mut n: size_t) {
    if n < 16 as size_t {
        let mut d: ::core::ffi::c_uchar = (0x90 as ::core::ffi::c_int
            | n as uint8_t as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        smart_str_appendl(
            x,
            &raw mut d as *const ::core::ffi::c_void as *const ::core::ffi::c_char,
            1 as size_t,
        );
    } else if n < 65536 as ::core::ffi::c_int as size_t {
        let mut buf: [::core::ffi::c_uchar; 3] = [0; 3];
        buf[0 as ::core::ffi::c_int as usize] = 0xdc as ::core::ffi::c_uchar;
        let mut val: uint16_t = __bswap_16(n as uint16_t) as uint16_t;
        memcpy(
            (&raw mut buf as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val as *const ::core::ffi::c_void,
            2 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            3 as size_t,
        );
    } else {
        let mut buf_0: [::core::ffi::c_uchar; 5] = [0; 5];
        buf_0[0 as ::core::ffi::c_int as usize] = 0xdd as ::core::ffi::c_uchar;
        let mut val_0: uint32_t = __bswap_32(n as uint32_t) as uint32_t;
        memcpy(
            (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_0 as *const ::core::ffi::c_void,
            4 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_0 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            5 as size_t,
        );
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_map(mut x: *mut smart_str, mut n: size_t) {
    if n < 16 as size_t {
        let mut d: ::core::ffi::c_uchar = (0x80 as ::core::ffi::c_int
            | n as uint8_t as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        smart_str_appendl(
            x,
            (&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut uint8_t as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            1 as size_t,
        );
    } else if n < 65536 as ::core::ffi::c_int as size_t {
        let mut buf: [::core::ffi::c_uchar; 3] = [0; 3];
        buf[0 as ::core::ffi::c_int as usize] = 0xde as ::core::ffi::c_uchar;
        let mut val: uint16_t = __bswap_16(n as uint16_t) as uint16_t;
        memcpy(
            (&raw mut buf as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val as *const ::core::ffi::c_void,
            2 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            3 as size_t,
        );
    } else {
        let mut buf_0: [::core::ffi::c_uchar; 5] = [0; 5];
        buf_0[0 as ::core::ffi::c_int as usize] = 0xdf as ::core::ffi::c_uchar;
        let mut val_0: uint32_t = __bswap_32(n as uint32_t) as uint32_t;
        memcpy(
            (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_0 as *const ::core::ffi::c_void,
            4 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_0 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            5 as size_t,
        );
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_str(mut x: *mut smart_str, mut l: size_t) {
    if l < 32 as size_t {
        let mut d: ::core::ffi::c_uchar = (0xa0 as ::core::ffi::c_int
            | l as uint8_t as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        smart_str_appendl(
            x,
            (&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut uint8_t as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            1 as size_t,
        );
    } else if l < 256 as size_t {
        let mut buf: [::core::ffi::c_uchar; 2] = [0; 2];
        buf[0 as ::core::ffi::c_int as usize] = 0xd9 as ::core::ffi::c_uchar;
        buf[1 as ::core::ffi::c_int as usize] = l as uint8_t as ::core::ffi::c_uchar;
        smart_str_appendl(
            x,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            2 as size_t,
        );
    } else if l < 65536 as ::core::ffi::c_int as size_t {
        let mut buf_0: [::core::ffi::c_uchar; 3] = [0; 3];
        buf_0[0 as ::core::ffi::c_int as usize] = 0xda as ::core::ffi::c_uchar;
        let mut val: uint16_t = __bswap_16(l as uint16_t) as uint16_t;
        memcpy(
            (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val as *const ::core::ffi::c_void,
            2 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_0 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            3 as size_t,
        );
    } else {
        let mut buf_1: [::core::ffi::c_uchar; 5] = [0; 5];
        buf_1[0 as ::core::ffi::c_int as usize] = 0xdb as ::core::ffi::c_uchar;
        let mut val_0: uint32_t = __bswap_32(l as uint32_t) as uint32_t;
        memcpy(
            (&raw mut buf_1 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_0 as *const ::core::ffi::c_void,
            4 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_1 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            5 as size_t,
        );
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_str_body(
    mut x: *mut smart_str,
    mut b: *const ::core::ffi::c_void,
    mut l: size_t,
) {
    smart_str_appendl(
        x,
        b as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void
            as *const ::core::ffi::c_char,
        l,
    );
}
#[inline]
unsafe extern "C" fn msgpack_pack_v4raw(mut x: *mut smart_str, mut l: size_t) {
    if l < 32 as size_t {
        let mut d: ::core::ffi::c_uchar = (0xa0 as ::core::ffi::c_int
            | l as uint8_t as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        smart_str_appendl(
            x,
            (&raw mut d as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut uint8_t as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            1 as size_t,
        );
    } else if l < 65536 as ::core::ffi::c_int as size_t {
        let mut buf: [::core::ffi::c_uchar; 3] = [0; 3];
        buf[0 as ::core::ffi::c_int as usize] = 0xda as ::core::ffi::c_uchar;
        let mut val: uint16_t = __bswap_16(l as uint16_t) as uint16_t;
        memcpy(
            (&raw mut buf as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val as *const ::core::ffi::c_void,
            2 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            3 as size_t,
        );
    } else {
        let mut buf_0: [::core::ffi::c_uchar; 5] = [0; 5];
        buf_0[0 as ::core::ffi::c_int as usize] = 0xdb as ::core::ffi::c_uchar;
        let mut val_0: uint32_t = __bswap_32(l as uint32_t) as uint32_t;
        memcpy(
            (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            &raw mut val_0 as *const ::core::ffi::c_void,
            4 as size_t,
        );
        smart_str_appendl(
            x,
            &raw mut buf_0 as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void
                as *const ::core::ffi::c_char,
            5 as size_t,
        );
    };
}
#[inline]
unsafe extern "C" fn msgpack_pack_v4raw_body(
    mut x: *mut smart_str,
    mut b: *const ::core::ffi::c_void,
    mut l: size_t,
) {
    smart_str_appendl(
        x,
        b as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void
            as *const ::core::ffi::c_char,
        l,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
