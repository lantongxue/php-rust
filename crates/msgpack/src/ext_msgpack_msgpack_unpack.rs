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
pub struct _zend_encoding {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_separate_class_constants_table(
        class_type: *mut zend_class_entry,
    ) -> *mut HashTable;
    fn object_init(arg: *mut zval);
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_update_ind(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_objects_store_del(object: *mut zend_object);
    static mut core_globals: _php_core_globals;
    static mut php_ce_incomplete_class: *mut zend_class_entry;
    fn php_store_class_name(object: *mut zval, name: *mut zend_string);
    fn zend_enum_get_case(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
    ) -> *mut zend_object;
    static mut msgpack_globals: zend_msgpack_globals;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int8_t = __int8_t;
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
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub type msgpack_serialize_type = ::core::ffi::c_uint;
pub const MSGPACK_SERIALIZE_TYPE_ENUM: msgpack_serialize_type = 6;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT_REFERENCE: msgpack_serialize_type = 5;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT: msgpack_serialize_type = 4;
pub const MSGPACK_SERIALIZE_TYPE_CUSTOM_OBJECT: msgpack_serialize_type = 3;
pub const MSGPACK_SERIALIZE_TYPE_RECURSIVE: msgpack_serialize_type = 2;
pub const MSGPACK_SERIALIZE_TYPE_REFERENCE: msgpack_serialize_type = 1;
pub const MSGPACK_SERIALIZE_TYPE_NONE: msgpack_serialize_type = 0;
pub type C2RustUnnamed_16 = ::core::ffi::c_int;
pub const MSGPACK_UNPACK_NOMEM_ERROR: C2RustUnnamed_16 = -2;
pub const MSGPACK_UNPACK_PARSE_ERROR: C2RustUnnamed_16 = -1;
pub const MSGPACK_UNPACK_CONTINUE: C2RustUnnamed_16 = 0;
pub const MSGPACK_UNPACK_EXTRA_BYTES: C2RustUnnamed_16 = 1;
pub const MSGPACK_UNPACK_SUCCESS: C2RustUnnamed_16 = 2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msgpack_var_hash {
    pub first: *mut ::core::ffi::c_void,
    pub last: *mut ::core::ffi::c_void,
    pub first_dtor: *mut ::core::ffi::c_void,
    pub last_dtor: *mut ::core::ffi::c_void,
    pub allowed_classes: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msgpack_unpack_data {
    pub retval: *mut zval,
    pub eof: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_int,
    pub count: ::core::ffi::c_uint,
    pub deps: ::core::ffi::c_long,
    pub stack: [::core::ffi::c_long; 1024],
    pub var_hash: msgpack_var_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct var_entries {
    pub used_slots: zend_long,
    pub next: *mut var_entries,
    pub data: [zval; 1024],
}
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_CLASS_CONST_IS_CASE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_PPP_MASK: ::core::ffi::c_int = ZEND_ACC_PUBLIC | ZEND_ACC_PROTECTED
    | ZEND_ACC_PRIVATE;
#[inline(always)]
unsafe extern "C" fn zend_class_constants_table(
    mut ce: *mut zend_class_entry,
) -> *mut HashTable {
    if (*ce).ce_flags & ZEND_ACC_HAS_AST_CONSTANTS as uint32_t != 0
        && !(*ce).mutable_data__ptr.is_null()
    {
        let mut mutable_data: *mut zend_class_mutable_data = *((compiler_globals
            .map_ptr_base as *mut ::core::ffi::c_char)
            .offset((*ce).mutable_data__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if !mutable_data.is_null() && !(*mutable_data).constants_table.is_null() {
            return (*mutable_data).constants_table
        } else {
            return zend_separate_class_constants_table(ce)
        }
    } else {
        return &raw mut (*ce).constants_table
    };
}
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
unsafe extern "C" fn zend_call_known_instance_method_with_1_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param: *mut zval,
) {
    zend_call_known_instance_method(fn_0, object, retval_ptr, 1 as uint32_t, param);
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData)
    } else {
        return zend_hash_update(ht, key, pData)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if !zv.is_null() { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const VAR_ENTRIES_MAX: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
unsafe extern "C" fn msgpack_var_push(
    mut var_hashx: *mut msgpack_var_hash,
) -> *mut zval {
    let mut var_hash: *mut var_entries = ::core::ptr::null_mut::<var_entries>();
    let mut prev: *mut var_entries = ::core::ptr::null_mut::<var_entries>();
    if var_hashx.is_null() {
        return ::core::ptr::null_mut::<zval>();
    }
    var_hash = (*var_hashx).last as *mut var_entries;
    while !var_hash.is_null() && (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long {
        prev = var_hash;
        var_hash = (*var_hash).next as *mut var_entries;
    }
    if var_hash.is_null() {
        var_hash = (if 0 != 0 {
            if ::core::mem::size_of::<var_entries>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<var_entries>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<var_entries>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<var_entries>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<var_entries>() as size_t)
        }) as *mut var_entries;
        (*var_hash).used_slots = 0 as zend_long;
        (*var_hash).next = ::core::ptr::null_mut::<var_entries>();
        if (*var_hashx).first.is_null() {
            (*var_hashx).first = var_hash as *mut ::core::ffi::c_void;
        } else {
            (*prev).next = var_hash as *mut var_entries;
        }
        (*var_hashx).last = var_hash as *mut ::core::ffi::c_void;
    }
    let fresh2 = (*var_hash).used_slots;
    (*var_hash).used_slots = (*var_hash).used_slots + 1;
    return (&raw mut (*var_hash).data as *mut zval).offset(fresh2 as isize) as *mut zval;
}
#[inline]
unsafe extern "C" fn msgpack_var_replace(mut old: *mut zval, mut new: *mut zval) {
    if !((zval_get_type(old) as ::core::ffi::c_int) < IS_ARRAY)
        && zval_get_type(old) as ::core::ffi::c_int != IS_REFERENCE
    {
        (*old).value.zv = new as *mut zval;
        (*old).u1.type_info = IS_INDIRECT as uint32_t;
    }
}
unsafe extern "C" fn msgpack_var_access(
    mut var_hashx: *mut msgpack_var_hash,
    mut id: zend_long,
) -> *mut zval {
    let mut var_hash: *mut var_entries = (*var_hashx).first as *mut var_entries;
    while id > VAR_ENTRIES_MAX as zend_long && !var_hash.is_null()
        && (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long
    {
        var_hash = (*var_hash).next as *mut var_entries;
        id -= VAR_ENTRIES_MAX as zend_long;
    }
    if var_hash.is_null() {
        return ::core::ptr::null_mut::<zval>();
    }
    if id > 0 as zend_long && id <= (*var_hash).used_slots {
        let mut zv: *mut zval = (&raw mut (*var_hash).data as *mut zval)
            .offset((id - 1 as zend_long) as isize) as *mut zval;
        if (zval_get_type(zv) as ::core::ffi::c_int == 12 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = (*zv).value.zv as *mut zval;
        }
        return zv;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn msgpack_stack_push(
    mut var_hashx: *mut msgpack_var_hash,
) -> *mut zval {
    let mut var_hash: *mut var_entries = ::core::ptr::null_mut::<var_entries>();
    let mut prev: *mut var_entries = ::core::ptr::null_mut::<var_entries>();
    if var_hashx.is_null() {
        return ::core::ptr::null_mut::<zval>();
    }
    var_hash = (*var_hashx).last_dtor as *mut var_entries;
    while !var_hash.is_null() && (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long {
        prev = var_hash;
        var_hash = (*var_hash).next as *mut var_entries;
    }
    if var_hash.is_null() {
        var_hash = (if 0 != 0 {
            if ::core::mem::size_of::<var_entries>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<var_entries>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<var_entries>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<var_entries>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<var_entries>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<var_entries>() as size_t)
        }) as *mut var_entries;
        (*var_hash).used_slots = 0 as zend_long;
        (*var_hash).next = ::core::ptr::null_mut::<var_entries>();
        if (*var_hashx).first_dtor.is_null() {
            (*var_hashx).first_dtor = var_hash as *mut ::core::ffi::c_void;
        } else {
            (*prev).next = var_hash as *mut var_entries;
        }
        (*var_hashx).last_dtor = var_hash as *mut ::core::ffi::c_void;
    }
    let fresh0 = (*var_hash).used_slots;
    (*var_hash).used_slots = (*var_hash).used_slots + 1;
    return (&raw mut (*var_hash).data as *mut zval).offset(fresh0 as isize) as *mut zval;
}
unsafe extern "C" fn msgpack_stack_pop(
    mut var_hashx: *mut msgpack_var_hash,
    mut v: *mut zval,
) {
    let mut var_hash: *mut var_entries = (*var_hashx).last_dtor as *mut var_entries;
    while !var_hash.is_null() && (*var_hash).used_slots == VAR_ENTRIES_MAX as zend_long {
        if !(*var_hash).next.is_null() && (*(*var_hash).next).used_slots == 0 {
            break;
        }
        var_hash = (*var_hash).next as *mut var_entries;
    }
    if var_hash.is_null() || (*var_hash).used_slots == 0 {
        return;
    }
    if (&raw mut (*var_hash).data as *mut zval)
        .offset(((*var_hash).used_slots - 1 as zend_long) as isize) as *mut zval == v
    {
        (*var_hash).used_slots -= 1;
        (*v).u1.type_info = IS_UNDEF as uint32_t;
    }
}
#[inline]
unsafe extern "C" fn update_property(
    mut ce: *const zend_class_entry,
    mut props: *mut HashTable,
    mut mangled: *mut zend_string,
    mut val: *mut zval,
) -> *mut zval {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut prop_len: size_t = 0;
    let mut new_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut unmangled: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut new_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut existing_propinfo: *mut zend_property_info = ::core::ptr::null_mut::<
        zend_property_info,
    >();
    if SUCCESS as ::core::ffi::c_int
        != zend_unmangle_property_name_ex(
            mangled,
            &raw mut class_name,
            &raw mut prop_name,
            &raw mut prop_len,
        ) as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<zval>();
    }
    unmangled = zend_string_init(prop_name, prop_len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    existing_propinfo = zend_hash_find_ptr(
        &raw const (*ce).properties_info,
        unmangled as *mut zend_string,
    ) as *mut zend_property_info;
    if (class_name.is_null()
        || strcmp(class_name, b"*\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(class_name, &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char)
            == 0) && !existing_propinfo.is_null()
        && (*existing_propinfo).flags & ZEND_ACC_PPP_MASK as uint32_t != 0
    {
        if (*existing_propinfo).flags & ZEND_ACC_PROTECTED as uint32_t != 0 {
            new_key = zend_mangle_property_name(
                b"*\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
                &raw mut (*unmangled).val as *mut ::core::ffi::c_char,
                (*unmangled).len,
                0 as ::core::ffi::c_int != 0,
            );
        } else if (*existing_propinfo).flags & ZEND_ACC_PRIVATE as uint32_t != 0 {
            if !class_name.is_null()
                && strcmp(class_name, b"*\0" as *const u8 as *const ::core::ffi::c_char)
                    != 0 as ::core::ffi::c_int
            {
                new_key = zend_mangle_property_name(
                    class_name,
                    strlen(class_name),
                    &raw mut (*unmangled).val as *mut ::core::ffi::c_char,
                    (*unmangled).len,
                    0 as ::core::ffi::c_int != 0,
                );
            } else {
                new_key = zend_mangle_property_name(
                    &raw mut (*(*(*existing_propinfo).ce).name).val
                        as *mut ::core::ffi::c_char,
                    (*(*(*existing_propinfo).ce).name).len,
                    &raw mut (*unmangled).val as *mut ::core::ffi::c_char,
                    (*unmangled).len,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        } else {
            new_key = unmangled;
        }
    } else {
        new_key = mangled;
    }
    let mut _pz: *mut zval = val;
    if (*_pz).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        zval_addref_p(_pz as *mut zval);
    }
    new_val = zend_hash_update_ind(props, new_key as *mut zend_string, val as *mut zval)
        as *mut zval;
    if new_key != unmangled {
        zend_string_release(unmangled as *mut zend_string);
    }
    if new_key != mangled {
        zend_string_release(new_key as *mut zend_string);
    }
    return new_val;
}
unsafe extern "C" fn msgpack_unserialize_class(
    mut container: *mut *mut zval,
    mut class_name: *mut zend_string,
    mut init_class: zend_bool,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut func_call_status: ::core::ffi::c_int = 0;
    let mut incomplete_class: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut user_func: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut container_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut container_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    container_val = if zval_get_type(*container) as ::core::ffi::c_int == IS_REFERENCE {
        &raw mut (*(**container).value.ref_0).val
    } else {
        *container
    };
    container_tmp.u1.type_info = IS_UNDEF as uint32_t;
    ce = zend_lookup_class(class_name);
    if ce.is_null() {
        if core_globals.unserialize_callback_func.is_null()
            || *core_globals
                .unserialize_callback_func
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\0' as i32
        {
            incomplete_class = 1 as ::core::ffi::c_int != 0;
            ce = php_ce_incomplete_class;
        } else {
            let mut _s: *const ::core::ffi::c_char = core_globals
                .unserialize_callback_func;
            let mut __z: *mut zval = &raw mut user_func;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            let mut __z_0: *mut zval = (&raw mut args as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
            let mut __s_0: *mut zend_string = class_name;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            func_call_status = _call_user_function_impl(
                ::core::ptr::null_mut::<zval>(),
                &raw mut user_func,
                &raw mut retval,
                1 as uint32_t,
                &raw mut args as *mut zval,
                ::core::ptr::null_mut::<HashTable>(),
            ) as ::core::ffi::c_int;
            zval_ptr_dtor(&raw mut user_func);
            if func_call_status != SUCCESS as ::core::ffi::c_int {
                if msgpack_globals.error_display {
                    zend_error(
                        E_WARNING,
                        b"[msgpack] (%s) defined (%s) but not found\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"msgpack_unserialize_class\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    );
                }
                incomplete_class = 1 as ::core::ffi::c_int != 0;
                ce = php_ce_incomplete_class;
            } else {
                ce = zend_lookup_class(class_name);
                if ce.is_null() {
                    if msgpack_globals.error_display {
                        zend_error(
                            E_WARNING,
                            b"[msgpack] (%s) Function %s() hasn't defined the class it was called for\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"msgpack_unserialize_class\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                        );
                    }
                    incomplete_class = 1 as ::core::ffi::c_int != 0;
                    ce = php_ce_incomplete_class;
                }
            }
        }
    }
    if !executor_globals.exception.is_null() {
        if msgpack_globals.error_display {
            zend_error(
                E_WARNING,
                b"[msgpack] (%s) Exception error\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"msgpack_unserialize_class\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if init_class as ::core::ffi::c_int != 0
        || incomplete_class as ::core::ffi::c_int != 0
    {
        if zval_get_type(container_val) as ::core::ffi::c_int == IS_ARRAY {
            let mut _z1: *mut zval = &raw mut container_tmp;
            let mut _z2: *const zval = container_val;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
        object_init_ex(container_val, ce);
        if zval_get_type(&raw mut container_tmp) as ::core::ffi::c_int != IS_UNDEF {
            let mut props: *mut HashTable = (*(*(*container_val).value.obj).handlers)
                .get_properties
                .expect(
                    "non-null function pointer",
                )((*container_val).value.obj as *mut zend_object);
            let mut __ht: *const HashTable = if zval_get_type(&raw mut container_tmp)
                as ::core::ffi::c_int == 7 as ::core::ffi::c_int
            {
                container_tmp.value.arr as *mut _zend_array
            } else if zval_get_type(&raw mut container_tmp) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                (*(*container_tmp.value.obj).handlers)
                    .get_properties
                    .expect(
                        "non-null function pointer",
                    )(container_tmp.value.obj as *mut zend_object) as *mut _zend_array
            } else {
                ::core::ptr::null_mut::<_zend_array>()
            };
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
            let mut __z_1: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                as *mut ::core::ffi::c_char)
                .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
            let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
            while _count > 0 as uint32_t {
                let mut _z: *mut zval = __z_1;
                if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    __z_1 = __z_1.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z_1 as *mut Bucket;
                    __z_1 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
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
                    str_key = __key;
                    val = _z;
                    if !str_key.is_null() {
                        update_property(ce, props, str_key, val);
                    }
                }
                _count = _count.wrapping_sub(1);
            }
            zval_ptr_dtor_nogc(&raw mut container_tmp);
        }
    }
    if incomplete_class {
        php_store_class_name(container_val, class_name);
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_var_init(
    mut var_hashx: *mut msgpack_var_hash,
) {
    (*var_hashx).last = NULL_0;
    (*var_hashx).first = (*var_hashx).last;
    (*var_hashx).last_dtor = NULL_0;
    (*var_hashx).first_dtor = (*var_hashx).last_dtor;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_var_destroy(
    mut var_hashx: *mut msgpack_var_hash,
    mut err: zend_bool,
) {
    let mut i: zend_long = 0;
    let mut next: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut var_hash: *mut var_entries = (*var_hashx).first as *mut var_entries;
    while !var_hash.is_null() {
        if err {
            i = (*var_hash).used_slots;
            while i > 0 as zend_long {
                zval_ptr_dtor(
                    (&raw mut (*var_hash).data as *mut zval)
                        .offset((i - 1 as zend_long) as isize) as *mut zval,
                );
                i -= 1;
            }
        }
        next = (*var_hash).next as *mut ::core::ffi::c_void;
        _efree(var_hash as *mut ::core::ffi::c_void);
        var_hash = next as *mut var_entries;
    }
    var_hash = (*var_hashx).first_dtor as *mut var_entries;
    while !var_hash.is_null() {
        i = (*var_hash).used_slots;
        while i > 0 as zend_long {
            zval_ptr_dtor(
                (&raw mut (*var_hash).data as *mut zval)
                    .offset((i - 1 as zend_long) as isize) as *mut zval,
            );
            i -= 1;
        }
        next = (*var_hash).next as *mut ::core::ffi::c_void;
        _efree(var_hash as *mut ::core::ffi::c_void);
        var_hash = next as *mut var_entries;
    }
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_uint8(
    mut unpack: *mut msgpack_unpack_data,
    mut data: uint8_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_uint16(
    mut unpack: *mut msgpack_unpack_data,
    mut data: uint16_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_uint32(
    mut unpack: *mut msgpack_unpack_data,
    mut data: uint32_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    if data <= ZEND_LONG_MAX as uint32_t {
        let mut __z: *mut zval = *obj;
        (*__z).value.lval = data as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        let mut __z_0: *mut zval = *obj;
        (*__z_0).value.dval = data as ::core::ffi::c_double;
        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn print_u64_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: uint64_t,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as uint64_t) as ::core::ffi::c_char
            as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
        num = num.wrapping_div(10 as uint64_t);
        if !(num > 0 as uint64_t) {
            break;
        }
    }
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_uint64(
    mut unpack: *mut msgpack_unpack_data,
    mut data: uint64_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    if data <= ZEND_LONG_MAX as uint64_t {
        let mut __z: *mut zval = *obj;
        (*__z).value.lval = data as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else if data
        <= ((1 as ::core::ffi::c_long) << 52 as ::core::ffi::c_int) as uint64_t
    {
        let mut __z_0: *mut zval = *obj;
        (*__z_0).value.dval = data as ::core::ffi::c_double;
        (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        let mut buf: [::core::ffi::c_char; 32] = [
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
        let mut ptr: *mut ::core::ffi::c_char = print_u64_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                ) as *mut ::core::ffi::c_char,
            data,
        );
        let mut _s: *const ::core::ffi::c_char = ptr;
        let mut __z_1: *mut zval = *obj;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_int8(
    mut unpack: *mut msgpack_unpack_data,
    mut data: int8_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_int16(
    mut unpack: *mut msgpack_unpack_data,
    mut data: int16_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_int32(
    mut unpack: *mut msgpack_unpack_data,
    mut data: int32_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_int64(
    mut unpack: *mut msgpack_unpack_data,
    mut data: int64_t,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.lval = data as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_float(
    mut unpack: *mut msgpack_unpack_data,
    mut data: ::core::ffi::c_float,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.dval = data as ::core::ffi::c_double;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_double(
    mut unpack: *mut msgpack_unpack_data,
    mut data: ::core::ffi::c_double,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    let mut __z: *mut zval = *obj;
    (*__z).value.dval = data;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_nil(
    mut unpack: *mut msgpack_unpack_data,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    (**obj).u1.type_info = IS_NULL as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_true(
    mut unpack: *mut msgpack_unpack_data,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    (**obj).u1.type_info = (if 1 as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_false(
    mut unpack: *mut msgpack_unpack_data,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    (**obj).u1.type_info = (if 0 as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_str(
    mut unpack: *mut msgpack_unpack_data,
    mut base: *const ::core::ffi::c_char,
    mut data: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_uint,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if len != 0 && data.is_null() || !(data.offset(len as isize) <= (*unpack).eof) {
        return MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
    }
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    if len == 0 as ::core::ffi::c_uint {
        let mut __z: *mut zval = *obj;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = *obj;
        let mut __s_0: *mut zend_string = zend_string_init(
            data,
            len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_ext(
    mut unpack: *mut msgpack_unpack_data,
    mut base: *const ::core::ffi::c_char,
    mut data: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_uint,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if len != 0 && data.is_null() || !(data.offset(len as isize) <= (*unpack).eof) {
        return MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
    }
    if ((*unpack).deps == 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_stack_push(&raw mut (*unpack).var_hash);
    }
    (**obj).u1.type_info = IS_NULL as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_array(
    mut unpack: *mut msgpack_unpack_data,
    mut count: ::core::ffi::c_uint,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps <= 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_var_push(&raw mut (*unpack).var_hash);
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if (if count
            < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            count
        } else {
            ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        }) as uint32_t <= 8 as uint32_t
        {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(
                if count
                    < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    count as uint32_t
                } else {
                    ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as uint32_t
                },
            ) as *mut zend_array
        }
    } else {
        _zend_new_array(
            if count
                < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                count as uint32_t
            } else {
                ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as uint32_t
            },
        ) as *mut zend_array
    };
    let mut __z: *mut zval = *obj;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if count != 0 {
        let fresh1 = (*unpack).deps;
        (*unpack).deps = (*unpack).deps + 1;
        (*unpack).stack[fresh1 as usize] = count as ::core::ffi::c_long;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_array_item(
    mut unpack: *mut msgpack_unpack_data,
    mut container: *mut *mut zval,
    mut obj: *mut zval,
) -> ::core::ffi::c_int {
    let mut nval: *mut zval = ::core::ptr::null_mut::<zval>();
    if (*container).is_null()
        || zval_get_type(*container) as ::core::ffi::c_int != IS_ARRAY
    {
        return -(1 as ::core::ffi::c_int);
    }
    nval = zend_hash_next_index_insert(
        (**container).value.arr as *mut HashTable,
        obj as *mut zval,
    ) as *mut zval;
    if (zval_get_type(obj) as ::core::ffi::c_int) < IS_ARRAY {
        if !::core::ptr::null_mut::<::core::ffi::c_void>().is_null()
            && (zval_get_type(
                ::core::ptr::null_mut::<::core::ffi::c_void>() as *mut zval,
            ) as ::core::ffi::c_int) < IS_ARRAY
        {
            msgpack_stack_pop(
                &raw mut (*unpack).var_hash,
                ::core::ptr::null_mut::<zval>(),
            );
        }
        if !obj.is_null() && (zval_get_type(obj) as ::core::ffi::c_int) < IS_ARRAY {
            msgpack_stack_pop(&raw mut (*unpack).var_hash, obj);
        }
        (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize] -= 1;
        if (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
            <= 0 as ::core::ffi::c_long
        {
            (*unpack).deps -= 1;
        }
    } else {
        msgpack_var_replace(obj, nval);
        (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize] -= 1;
        if (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
            <= 0 as ::core::ffi::c_long
        {
            (*unpack).deps -= 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_map(
    mut unpack: *mut msgpack_unpack_data,
    mut count: ::core::ffi::c_uint,
    mut obj: *mut *mut zval,
) -> ::core::ffi::c_int {
    if ((*unpack).deps <= 0 as ::core::ffi::c_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        *obj = (*unpack).retval;
    } else {
        *obj = msgpack_var_push(&raw mut (*unpack).var_hash);
    }
    if count != 0 {
        let fresh3 = (*unpack).deps;
        (*unpack).deps = (*unpack).deps + 1;
        (*unpack).stack[fresh3 as usize] = count as ::core::ffi::c_long;
    }
    (*unpack).type_0 = MSGPACK_SERIALIZE_TYPE_NONE as ::core::ffi::c_int;
    (*unpack).count = count;
    if count == 0 as ::core::ffi::c_uint {
        if msgpack_globals.php_only as ::core::ffi::c_int != 0 || !msgpack_globals.assoc
        {
            object_init(*obj);
        } else {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = *obj;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
    } else {
        (**obj).u1.type_info = IS_NULL as uint32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_unserialize_map_item(
    mut unpack: *mut msgpack_unpack_data,
    mut container: *mut *mut zval,
    mut key: *mut zval,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut deps: ::core::ffi::c_long = 0;
    let mut nval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut container_val: *mut zval = ::core::ptr::null_mut::<zval>();
    if msgpack_globals.php_only {
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        if zval_get_type(key) as ::core::ffi::c_int == IS_NULL {
            (*unpack).type_0 = MSGPACK_SERIALIZE_TYPE_NONE as ::core::ffi::c_int;
            if zval_get_type(val) as ::core::ffi::c_int == IS_LONG {
                match (*val).value.lval {
                    1 => {
                        let mut __zv: *mut zval = *container;
                        if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
                            let mut _ref: *mut zend_reference = (if 0 != 0 {
                                if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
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
                            (*_ref).sources.ptr = ::core::ptr::null_mut::<
                                _zend_property_info,
                            >();
                            (*__zv).value.ref_0 = _ref;
                            (*__zv).u1.type_info = IS_REFERENCE_EX as uint32_t;
                        }
                    }
                    2 | 3 | 5 | 4 | 6 => {
                        (*unpack).type_0 = (*val).value.lval as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            } else if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                msgpack_unserialize_class(
                    container,
                    (*val).value.str_0 as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                );
            } else if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
                if zval_get_type(*container) as ::core::ffi::c_int == IS_OBJECT
                    && {
                        ce = (*(**container).value.obj).ce as *mut zend_class_entry;
                        !ce.is_null()
                            && {
                                ce = (*(**container).value.obj).ce as *mut zend_class_entry;
                                !(*ce).__serialize.is_null()
                            }
                    }
                {
                    let mut param: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut _z1_0: *mut zval = &raw mut param;
                    let mut _z2_0: *const zval = val;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                        zend_gc_addref(&raw mut (*_gc_0).gc);
                    }
                    zend_call_known_instance_method_with_1_params(
                        (*ce).__unserialize as *mut zend_function,
                        (**container).value.obj as *mut zend_object,
                        ::core::ptr::null_mut::<zval>(),
                        &raw mut param,
                    );
                    if !executor_globals.exception.is_null() {
                        (*(**container).value.obj).gc.u.type_info
                            |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    zval_ptr_dtor(&raw mut param);
                }
            }
            zval_ptr_dtor(key as *mut zval);
            zval_ptr_dtor(val as *mut zval);
            if !val.is_null() && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY {
                msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
            }
            if !key.is_null() && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY {
                msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
            }
            (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize] -= 1;
            if (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                <= 0 as ::core::ffi::c_long
            {
                (*unpack).deps -= 1;
            }
            return 0 as ::core::ffi::c_int;
        } else {
            let mut type_0: ::core::ffi::c_int = (*unpack).type_0;
            (*unpack).type_0 = MSGPACK_SERIALIZE_TYPE_NONE as ::core::ffi::c_int;
            match type_0 {
                3 => {
                    if zval_get_type(key) as ::core::ffi::c_int != IS_STRING {
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                    }
                    ce = msgpack_unserialize_class(
                        container,
                        (*key).value.str_0 as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    if ce.is_null() {
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    if (*ce).unserialize.is_none() {
                        if msgpack_globals.error_display {
                            zend_error(
                                E_WARNING,
                                b"[msgpack] (%s) Class %s has no unserializer\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"msgpack_unserialize_map_item\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            );
                        }
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    (*ce)
                        .unserialize
                        .expect(
                            "non-null function pointer",
                        )(
                        *container,
                        ce as *mut zend_class_entry,
                        &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_uchar,
                        (*(*val).value.str_0).len.wrapping_add(1 as size_t),
                        ::core::ptr::null_mut::<zend_unserialize_data>(),
                    );
                    zval_ptr_dtor(key as *mut zval);
                    zval_ptr_dtor(val as *mut zval);
                    if !val.is_null()
                        && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                    }
                    if !key.is_null()
                        && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                    }
                    (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        -= 1;
                    if (*unpack)
                        .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        <= 0 as ::core::ffi::c_long
                    {
                        (*unpack).deps -= 1;
                    }
                    return 0 as ::core::ffi::c_int;
                }
                6 => {
                    if zval_get_type(key) as ::core::ffi::c_int != IS_STRING {
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                    }
                    ce = msgpack_unserialize_class(
                        container,
                        (*key).value.str_0 as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    if ce.is_null() || ce == php_ce_incomplete_class {
                        if msgpack_globals.error_display {
                            zend_error(
                                E_WARNING,
                                b"[msgpack] (%s) Enum definition %s could not be loaded\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"msgpack_unserialize_map_item\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*key).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                            );
                        }
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    if (*ce).ce_flags & ZEND_ACC_ENUM as uint32_t == 0 {
                        if msgpack_globals.error_display {
                            zend_error(
                                E_WARNING,
                                b"[msgpack] (%s) Class %s is expected to be an Enum\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"msgpack_unserialize_map_item\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            );
                        }
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    let mut constant: *mut zend_class_constant = zend_hash_find_ptr(
                        zend_class_constants_table(ce),
                        (*val).value.str_0 as *mut zend_string,
                    ) as *mut zend_class_constant;
                    if constant.is_null()
                        || (*constant).value.u2.constant_flags
                            & ZEND_CLASS_CONST_IS_CASE as uint32_t == 0
                    {
                        if msgpack_globals.error_display {
                            zend_error(
                                E_WARNING,
                                b"[msgpack] (%s) Enum case %s does not exist in Enum %s\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"msgpack_unserialize_map_item\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*val).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            );
                        }
                        zval_ptr_dtor(key as *mut zval);
                        zval_ptr_dtor(val as *mut zval);
                        if !val.is_null()
                            && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                        }
                        if !key.is_null()
                            && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                        {
                            msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                        }
                        (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            -= 1;
                        if (*unpack)
                            .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                            <= 0 as ::core::ffi::c_long
                        {
                            (*unpack).deps -= 1;
                        }
                        return 0 as ::core::ffi::c_int;
                    }
                    let mut enum_instance: *mut zend_object = zend_enum_get_case(
                        ce,
                        (*val).value.str_0 as *mut zend_string,
                    );
                    let mut __z: *mut zval = *container;
                    let mut __o: *mut zend_object = enum_instance;
                    zend_gc_addref(&raw mut (*__o).gc);
                    (*__z).value.obj = __o as *mut zend_object;
                    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                    zval_ptr_dtor(key as *mut zval);
                    zval_ptr_dtor(val as *mut zval);
                    if !val.is_null()
                        && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                    }
                    if !key.is_null()
                        && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                    }
                    (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        -= 1;
                    if (*unpack)
                        .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        <= 0 as ::core::ffi::c_long
                    {
                        (*unpack).deps -= 1;
                    }
                    return 0 as ::core::ffi::c_int;
                }
                2 | 4 | 5 => {
                    let mut rval: *mut zval = ::core::ptr::null_mut::<zval>();
                    rval = msgpack_var_access(
                        &raw mut (*unpack).var_hash,
                        (*val).value.lval - 1 as zend_long,
                    );
                    if rval.is_null() {
                        if ((*val).value.lval == 1 as zend_long) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            rval = (*unpack).retval;
                        } else {
                            if msgpack_globals.error_display {
                                zend_error(
                                    E_WARNING,
                                    b"[msgpack] (%s) Invalid references value: %ld\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    b"msgpack_unserialize_map_item\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*val).value.lval as ::core::ffi::c_long
                                        - 1 as ::core::ffi::c_long,
                                );
                            }
                            zval_ptr_dtor(key as *mut zval);
                            zval_ptr_dtor(val as *mut zval);
                            if !val.is_null()
                                && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                            {
                                msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                            }
                            if !key.is_null()
                                && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                            {
                                msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                            }
                            (*unpack)
                                .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                                -= 1;
                            if (*unpack)
                                .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                                <= 0 as ::core::ffi::c_long
                            {
                                (*unpack).deps -= 1;
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    if !container.is_null() {
                        zval_ptr_dtor(*container);
                    }
                    let mut _z1_1: *mut zval = *container;
                    let mut _z2_1: *const zval = rval;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                        zend_gc_addref(&raw mut (*_gc_1).gc);
                    }
                    if type_0
                        == MSGPACK_SERIALIZE_TYPE_OBJECT_REFERENCE as ::core::ffi::c_int
                    {
                        let mut __zv_0: *mut zval = *container;
                        if !(zval_get_type(__zv_0) as ::core::ffi::c_int == IS_REFERENCE)
                        {
                            let mut _ref_0: *mut zend_reference = (if 0 != 0 {
                                if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                            }) as *mut zend_reference;
                            zend_gc_set_refcount(&raw mut (*_ref_0).gc, 1 as uint32_t);
                            (*_ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
                            let mut _z1_2: *mut zval = &raw mut (*_ref_0).val;
                            let mut _z2_2: *const zval = __zv_0;
                            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                            (*_z1_2).value.counted = _gc_2;
                            (*_z1_2).u1.type_info = _t_2;
                            (*_ref_0).sources.ptr = ::core::ptr::null_mut::<
                                _zend_property_info,
                            >();
                            (*__zv_0).value.ref_0 = _ref_0;
                            (*__zv_0).u1.type_info = IS_REFERENCE_EX as uint32_t;
                        }
                    }
                    zval_ptr_dtor(key as *mut zval);
                    zval_ptr_dtor(val as *mut zval);
                    if !val.is_null()
                        && (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
                    }
                    if !key.is_null()
                        && (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY
                    {
                        msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
                    }
                    (*unpack).stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        -= 1;
                    if (*unpack)
                        .stack[((*unpack).deps - 1 as ::core::ffi::c_long) as usize]
                        <= 0 as ::core::ffi::c_long
                    {
                        (*unpack).deps -= 1;
                    }
                    return 0 as ::core::ffi::c_int;
                }
                _ => {}
            }
        }
    }
    container_val = if zval_get_type(*container) as ::core::ffi::c_int == IS_REFERENCE {
        &raw mut (*(**container).value.ref_0).val
    } else {
        *container
    };
    if !msgpack_globals.assoc
        && zval_get_type(container_val) as ::core::ffi::c_int != IS_ARRAY
        && zval_get_type(container_val) as ::core::ffi::c_int != IS_OBJECT
    {
        object_init(container_val);
    }
    if zval_get_type(container_val) as ::core::ffi::c_int == IS_OBJECT {
        match zval_get_type(key) as ::core::ffi::c_int {
            IS_LONG => {
                nval = zend_hash_index_update(
                    (*(*(*container_val).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*container_val).value.obj as *mut zend_object),
                    (*key).value.lval as zend_ulong,
                    val as *mut zval,
                ) as *mut zval;
                if nval.is_null() {
                    zval_ptr_dtor(val as *mut zval);
                    if msgpack_globals.error_display {
                        zend_error(
                            E_WARNING,
                            b"[msgpack] (%s) illegal offset type, skip this decoding\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"msgpack_unserialize_map_item\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
            }
            IS_STRING => {
                if (*(*container_val).value.obj).ce != php_ce_incomplete_class {
                    nval = update_property(
                        (*(*container_val).value.obj).ce,
                        (*(*(*container_val).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*container_val).value.obj as *mut zend_object),
                        (*key).value.str_0 as *mut zend_string,
                        val,
                    );
                    zval_ptr_dtor(key as *mut zval);
                    zval_ptr_dtor(val as *mut zval);
                } else {
                    nval = zend_symtable_update(
                        (*(*(*container_val).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*container_val).value.obj as *mut zend_object),
                        (*key).value.str_0 as *mut zend_string,
                        val as *mut zval,
                    ) as *mut zval;
                    if nval.is_null() {
                        zval_ptr_dtor(val as *mut zval);
                        if msgpack_globals.error_display {
                            zend_error(
                                E_WARNING,
                                b"[msgpack] (%s) illegal offset type, skip this decoding\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"msgpack_unserialize_map_item\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    zval_ptr_dtor(key as *mut zval);
                }
            }
            _ => {
                if msgpack_globals.error_display {
                    zend_error(
                        E_WARNING,
                        b"[msgpack] (%s) illegal key type\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"msgpack_unserialize_map_item\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                if msgpack_globals.illegal_key_insert {
                    nval = zend_hash_next_index_insert(
                        (*(*(*container_val).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*container_val).value.obj as *mut zend_object),
                        key as *mut zval,
                    ) as *mut zval;
                    if nval.is_null() {
                        zval_ptr_dtor(key as *mut zval);
                    }
                    nval = zend_hash_next_index_insert(
                        (*(*(*container_val).value.obj).handlers)
                            .get_properties
                            .expect(
                                "non-null function pointer",
                            )((*container_val).value.obj as *mut zend_object),
                        val as *mut zval,
                    ) as *mut zval;
                    if nval.is_null() {
                        zval_ptr_dtor(val as *mut zval);
                    }
                } else {
                    let mut skey: *mut zend_string = zval_try_get_string(
                        key as *mut zval,
                    );
                    if skey.is_null() && !executor_globals.exception.is_null() {
                        zend_object_release(executor_globals.exception);
                        executor_globals.exception = ::core::ptr::null_mut::<
                            zend_object,
                        >();
                    }
                    if skey.is_null()
                        || {
                            nval = zend_symtable_update(
                                (*(*(*container_val).value.obj).handlers)
                                    .get_properties
                                    .expect(
                                        "non-null function pointer",
                                    )((*container_val).value.obj as *mut zend_object),
                                skey as *mut zend_string,
                                val as *mut zval,
                            ) as *mut zval;
                            nval.is_null()
                        }
                    {
                        zval_ptr_dtor(val as *mut zval);
                    }
                    if !skey.is_null() {
                        zend_string_release(skey as *mut zend_string);
                    }
                }
            }
        }
    } else {
        if zval_get_type(container_val) as ::core::ffi::c_int != IS_ARRAY {
            let mut __arr: *mut zend_array = if 0 != 0 {
                if (if (*unpack).count
                    < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    (*unpack).count
                } else {
                    ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                }) as uint32_t <= 8 as uint32_t
                {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(
                        if (*unpack).count
                            < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                        {
                            (*unpack).count as uint32_t
                        } else {
                            ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                                as uint32_t
                        },
                    ) as *mut zend_array
                }
            } else {
                _zend_new_array(
                    if (*unpack).count
                        < ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                    {
                        (*unpack).count as uint32_t
                    } else {
                        ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                            as uint32_t
                    },
                ) as *mut zend_array
            };
            let mut __z_0: *mut zval = container_val;
            (*__z_0).value.arr = __arr as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_hash_real_init_mixed((*container_val).value.arr as *mut HashTable);
        }
        match zval_get_type(key) as ::core::ffi::c_int {
            IS_LONG => {
                nval = zend_hash_index_update(
                    (*container_val).value.arr as *mut HashTable,
                    (*key).value.lval as zend_ulong,
                    val as *mut zval,
                ) as *mut zval;
                if nval.is_null() {
                    zval_ptr_dtor(val as *mut zval);
                    if msgpack_globals.error_display {
                        zend_error(
                            E_WARNING,
                            b"[msgpack] (%s) illegal offset type, skip this decoding\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"msgpack_unserialize_map_item\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
            }
            IS_STRING => {
                nval = zend_symtable_update(
                    (*container_val).value.arr as *mut HashTable,
                    (*key).value.str_0 as *mut zend_string,
                    val as *mut zval,
                ) as *mut zval;
                if nval.is_null() {
                    zval_ptr_dtor(val as *mut zval);
                    if msgpack_globals.error_display {
                        zend_error(
                            E_WARNING,
                            b"[msgpack] (%s) illegal offset type, skip this decoding\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"msgpack_unserialize_map_item\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
                zval_ptr_dtor(key as *mut zval);
            }
            _ => {
                if msgpack_globals.error_display {
                    zend_error(
                        E_WARNING,
                        b"[msgpack] (%s) illegal key type\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"msgpack_unserialize_map_item\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                if msgpack_globals.illegal_key_insert {
                    nval = zend_hash_next_index_insert(
                        (*container_val).value.arr as *mut HashTable,
                        key as *mut zval,
                    ) as *mut zval;
                    if nval.is_null() {
                        zval_ptr_dtor(key as *mut zval);
                    }
                    nval = zend_hash_next_index_insert(
                        (*container_val).value.arr as *mut HashTable,
                        val as *mut zval,
                    ) as *mut zval;
                    if nval.is_null() {
                        zval_ptr_dtor(val as *mut zval);
                    }
                } else {
                    let mut skey_0: *mut zend_string = zval_try_get_string(
                        key as *mut zval,
                    );
                    if skey_0.is_null() && !executor_globals.exception.is_null() {
                        zend_object_release(executor_globals.exception);
                        executor_globals.exception = ::core::ptr::null_mut::<
                            zend_object,
                        >();
                    }
                    if skey_0.is_null()
                        || {
                            nval = zend_symtable_update(
                                (*container_val).value.arr as *mut HashTable,
                                skey_0 as *mut zend_string,
                                val as *mut zval,
                            ) as *mut zval;
                            nval.is_null()
                        }
                    {
                        zval_ptr_dtor(val as *mut zval);
                    }
                    if !skey_0.is_null() {
                        zend_string_release(skey_0 as *mut zend_string);
                    }
                }
            }
        }
    }
    if (zval_get_type(val) as ::core::ffi::c_int) < IS_ARRAY {
        msgpack_stack_pop(&raw mut (*unpack).var_hash, val);
    } else {
        msgpack_var_replace(val, nval);
    }
    if (zval_get_type(key) as ::core::ffi::c_int) < IS_ARRAY {
        msgpack_stack_pop(&raw mut (*unpack).var_hash, key);
    }
    deps = (*unpack).deps - 1 as ::core::ffi::c_long;
    (*unpack).stack[deps as usize] -= 1;
    if (*unpack).stack[deps as usize] == 0 as ::core::ffi::c_long {
        (*unpack).deps -= 1;
        if msgpack_globals.php_only as ::core::ffi::c_int != 0
            && zval_get_type(container_val) as ::core::ffi::c_int == IS_OBJECT
            && (*(*container_val).value.obj).ce != php_ce_incomplete_class
            && zend_hash_str_exists(
                &raw mut (*(*(*container_val).value.obj).ce).function_table,
                b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int != 0
        {
            let mut wakeup: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut r: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _s: *const ::core::ffi::c_char = b"__wakeup\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_1: *mut zval = &raw mut wakeup;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            _call_user_function_impl(
                container_val,
                &raw mut wakeup,
                &raw mut r,
                0 as uint32_t,
                ::core::ptr::null_mut::<zval>(),
                ::core::ptr::null_mut::<HashTable>(),
            );
            zval_ptr_dtor(&raw mut r);
            zval_ptr_dtor(&raw mut wakeup);
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
