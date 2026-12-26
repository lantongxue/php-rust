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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_register_internal_class(
        class_entry: *mut zend_class_entry,
    ) -> *mut zend_class_entry;
    fn zend_declare_class_constant_long(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: zend_long,
    );
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
    fn zend_object_is_true(op: *const zval) -> bool;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn msgpack_unserialize_var_init(var_hashx: *mut msgpack_var_hash);
    fn msgpack_unserialize_var_destroy(var_hashx: *mut msgpack_var_hash, err: zend_bool);
    fn msgpack_unserialize_uint8(
        unpack: *mut msgpack_unpack_data,
        data: uint8_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_uint16(
        unpack: *mut msgpack_unpack_data,
        data: uint16_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_uint32(
        unpack: *mut msgpack_unpack_data,
        data: uint32_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_uint64(
        unpack: *mut msgpack_unpack_data,
        data: uint64_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_int8(
        unpack: *mut msgpack_unpack_data,
        data: int8_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_int16(
        unpack: *mut msgpack_unpack_data,
        data: int16_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_int32(
        unpack: *mut msgpack_unpack_data,
        data: int32_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_int64(
        unpack: *mut msgpack_unpack_data,
        data: int64_t,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_float(
        unpack: *mut msgpack_unpack_data,
        data: ::core::ffi::c_float,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_double(
        unpack: *mut msgpack_unpack_data,
        data: ::core::ffi::c_double,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_nil(
        unpack: *mut msgpack_unpack_data,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_true(
        unpack: *mut msgpack_unpack_data,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_false(
        unpack: *mut msgpack_unpack_data,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_str(
        unpack: *mut msgpack_unpack_data,
        base: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_char,
        len: ::core::ffi::c_uint,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_ext(
        unpack: *mut msgpack_unpack_data,
        base: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_char,
        len: ::core::ffi::c_uint,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_array(
        unpack: *mut msgpack_unpack_data,
        count: ::core::ffi::c_uint,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_array_item(
        unpack: *mut msgpack_unpack_data,
        container: *mut *mut zval,
        obj: *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_map(
        unpack: *mut msgpack_unpack_data,
        count: ::core::ffi::c_uint,
        obj: *mut *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_unserialize_map_item(
        unpack: *mut msgpack_unpack_data,
        container: *mut *mut zval,
        key: *mut zval,
        val: *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_convert_object(
        return_value: *mut zval,
        object: *mut zval,
        value: *mut zval,
    ) -> ::core::ffi::c_int;
    fn msgpack_convert_template(
        return_value: *mut zval,
        tpl: *mut zval,
        value: *mut zval,
    ) -> ::core::ffi::c_int;
    static mut msgpack_globals: zend_msgpack_globals;
    fn php_msgpack_serialize(buf: *mut smart_str, val: *mut zval);
    fn php_msgpack_unserialize(
        return_value: *mut zval,
        str: *mut ::core::ffi::c_char,
        str_len: size_t,
    ) -> ::core::ffi::c_int;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_function_entry = _zend_function_entry;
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
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const MSGPACK_ACS_EXT_VALUE: C2RustUnnamed_16 = 34;
pub const MSGPACK_ACS_BIN_VALUE: C2RustUnnamed_16 = 33;
pub const MSGPACK_ACS_STR_VALUE: C2RustUnnamed_16 = 32;
pub const MSGPACK_CS_MAP_32: C2RustUnnamed_16 = 31;
pub const MSGPACK_CS_MAP_16: C2RustUnnamed_16 = 30;
pub const MSGPACK_CS_ARRAY_32: C2RustUnnamed_16 = 29;
pub const MSGPACK_CS_ARRAY_16: C2RustUnnamed_16 = 28;
pub const MSGPACK_CS_STR_32: C2RustUnnamed_16 = 27;
pub const MSGPACK_CS_STR_16: C2RustUnnamed_16 = 26;
pub const MSGPACK_CS_STR_8: C2RustUnnamed_16 = 25;
pub const MSGPACK_CS_FIXEXT_16: C2RustUnnamed_16 = 24;
pub const MSGPACK_CS_FIXEXT_8: C2RustUnnamed_16 = 23;
pub const MSGPACK_CS_FIXEXT_4: C2RustUnnamed_16 = 22;
pub const MSGPACK_CS_FIXEXT_2: C2RustUnnamed_16 = 21;
pub const MSGPACK_CS_FIXEXT_1: C2RustUnnamed_16 = 20;
pub const MSGPACK_CS_INT_64: C2RustUnnamed_16 = 19;
pub const MSGPACK_CS_INT_32: C2RustUnnamed_16 = 18;
pub const MSGPACK_CS_INT_16: C2RustUnnamed_16 = 17;
pub const MSGPACK_CS_INT_8: C2RustUnnamed_16 = 16;
pub const MSGPACK_CS_UINT_64: C2RustUnnamed_16 = 15;
pub const MSGPACK_CS_UINT_32: C2RustUnnamed_16 = 14;
pub const MSGPACK_CS_UINT_16: C2RustUnnamed_16 = 13;
pub const MSGPACK_CS_UINT_8: C2RustUnnamed_16 = 12;
pub const MSGPACK_CS_DOUBLE: C2RustUnnamed_16 = 11;
pub const MSGPACK_CS_FLOAT: C2RustUnnamed_16 = 10;
pub const MSGPACK_CS_EXT_32: C2RustUnnamed_16 = 9;
pub const MSGPACK_CS_EXT_16: C2RustUnnamed_16 = 8;
pub const MSGPACK_CS_EXT_8: C2RustUnnamed_16 = 7;
pub const MSGPACK_CS_BIN_32: C2RustUnnamed_16 = 6;
pub const MSGPACK_CS_BIN_16: C2RustUnnamed_16 = 5;
pub const MSGPACK_CS_BIN_8: C2RustUnnamed_16 = 4;
pub const MSGPACK_CS_HEADER: C2RustUnnamed_16 = 0;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const MSGPACK_CT_MAP_VALUE: C2RustUnnamed_17 = 2;
pub const MSGPACK_CT_MAP_KEY: C2RustUnnamed_17 = 1;
pub const MSGPACK_CT_ARRAY_ITEM: C2RustUnnamed_17 = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_int;
pub const MSGPACK_UNPACK_NOMEM_ERROR: C2RustUnnamed_18 = -2;
pub const MSGPACK_UNPACK_PARSE_ERROR: C2RustUnnamed_18 = -1;
pub const MSGPACK_UNPACK_CONTINUE: C2RustUnnamed_18 = 0;
pub const MSGPACK_UNPACK_EXTRA_BYTES: C2RustUnnamed_18 = 1;
pub const MSGPACK_UNPACK_SUCCESS: C2RustUnnamed_18 = 2;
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
pub struct msgpack_unpack_stack {
    pub obj: *mut zval,
    pub count: size_t,
    pub ct: ::core::ffi::c_uint,
    pub map_key: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msgpack_unpack_context {
    pub user: msgpack_unpack_data,
    pub cs: ::core::ffi::c_uint,
    pub trail: ::core::ffi::c_uint,
    pub top: ::core::ffi::c_uint,
    pub stack: [msgpack_unpack_stack; 1024],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub i: uint64_t,
    pub f: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub i: uint32_t,
    pub f: ::core::ffi::c_float,
}
pub type msgpack_unpack_t = msgpack_unpack_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_msgpack_unpacker_t {
    pub buffer: smart_str,
    pub retval: zval,
    pub offset: ::core::ffi::c_long,
    pub mp: msgpack_unpack_t,
    pub php_only: ::core::ffi::c_long,
    pub assoc: zend_bool,
    pub finished: zend_bool,
    pub error: ::core::ffi::c_int,
    pub object: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_msgpack_base_t {
    pub php_only: ::core::ffi::c_long,
    pub assoc: zend_bool,
    pub object: zend_object,
    pub force_f32: zend_bool,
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
pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 97] = unsafe {
    ::core::mem::transmute::<
        [u8; 97],
        [::core::ffi::c_char; 97],
    >(
        *b"int msgpack_unserialize_execute(struct msgpack_unpack_context *, const char *, size_t, size_t *)\0",
    )
};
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
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn i_zend_is_true(mut op: *const zval) -> bool {
    let mut result: bool = 0 as ::core::ffi::c_int != 0;
    loop {
        match zval_get_type(op) as ::core::ffi::c_int {
            IS_TRUE => {
                result = 1 as ::core::ffi::c_int != 0;
                break;
            }
            IS_LONG => {
                if (*op).value.lval != 0 {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_DOUBLE => {
                if ((*op).value.dval.is_nan() as i32 != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                }
                if (*op).value.dval != 0. {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_STRING => {
                if (*(*op).value.str_0).len > 1 as size_t
                    || (*(*op).value.str_0).len != 0
                        && *(&raw mut (*(*op).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int != '0' as i32
                {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_ARRAY => {
                if zend_hash_num_elements((*op).value.arr) != 0 {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_OBJECT => {
                if ((*(*(*op).value.obj).handlers).cast_object
                    == Some(
                        zend_std_cast_object_tostring
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut zval,
                                ::core::ffi::c_int,
                            ) -> zend_result,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    result = 1 as ::core::ffi::c_int != 0;
                } else {
                    result = zend_object_is_true(op);
                }
                break;
            }
            IS_RESOURCE => {
                if ((*(*op).value.res).handle != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    result = 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_REFERENCE => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
            _ => {
                break;
            }
        }
    }
    return result;
}
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
            ((*ce).default_properties_count
                - (if (*ce).ce_flags & ZEND_ACC_USE_GUARDS as uint32_t != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                })) as size_t,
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if !(*str).s.is_null() {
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
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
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
pub const MSGPACK_EMBED_STACK_SIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn msgpack_unserialize_root(
    mut unpack: *mut msgpack_unpack_data,
) -> *mut zval {
    (*unpack).deps = 0 as ::core::ffi::c_long;
    (*unpack).type_0 = MSGPACK_SERIALIZE_TYPE_NONE as ::core::ffi::c_int;
    msgpack_unserialize_var_init(&raw mut (*unpack).var_hash);
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn msgpack_unserialize_init(mut ctx: *mut msgpack_unpack_context) {
    (*ctx).cs = MSGPACK_CS_HEADER as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*ctx).trail = 0 as ::core::ffi::c_uint;
    (*ctx).top = 0 as ::core::ffi::c_uint;
    (*ctx).stack[0 as ::core::ffi::c_int as usize].obj = msgpack_unserialize_root(
        &raw mut (*ctx).user,
    );
}
unsafe extern "C" fn msgpack_unserialize_execute(
    mut ctx: *mut msgpack_unpack_context,
    mut data: *const ::core::ffi::c_char,
    mut len: size_t,
    mut off: *mut size_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    '_c2rust_label: {
        if len >= *off {} else {
            __assert_fail(
                b"len >= *off\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r622-msgpack/build/msgpack/unpack_template.h\0"
                    as *const u8 as *const ::core::ffi::c_char,
                96 as ::core::ffi::c_uint,
                __ASSERT_FUNCTION.as_ptr(),
            );
        }
    };
    let mut p: *const ::core::ffi::c_uchar = (data as *mut ::core::ffi::c_uchar)
        .offset(*off as isize);
    let pe: *const ::core::ffi::c_uchar = (data as *mut ::core::ffi::c_uchar)
        .offset(len as isize);
    let mut n: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
    let mut trail: ::core::ffi::c_uint = (*ctx).trail;
    let mut cs: ::core::ffi::c_uint = (*ctx).cs;
    let mut top: ::core::ffi::c_uint = (*ctx).top;
    let mut stack: *mut msgpack_unpack_stack = &raw mut (*ctx).stack
        as *mut msgpack_unpack_stack;
    let mut user: *mut msgpack_unpack_data = &raw mut (*ctx).user;
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut c: *mut msgpack_unpack_stack = ::core::ptr::null_mut::<
        msgpack_unpack_stack,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    if p == pe {
        current_block = 13755720822530626890;
    } else {
        current_block = 11006700562992250127;
    }
    '__out: loop {
        match current_block {
            13755720822530626890 => {
                ret = 0 as ::core::ffi::c_int;
                break;
            }
            _ => {
                match cs {
                    0 => {
                        if 0 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int
                        {
                            ret = msgpack_unserialize_uint8(
                                user,
                                *(p as *mut uint8_t),
                                &raw mut obj,
                            );
                            if ret < 0 as ::core::ffi::c_int {
                                break;
                            }
                            current_block = 17607097715439221970;
                        } else if 0xe0 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0xff as ::core::ffi::c_int
                        {
                            ret = msgpack_unserialize_int8(
                                user,
                                *(p as *mut int8_t),
                                &raw mut obj,
                            );
                            if ret < 0 as ::core::ffi::c_int {
                                break;
                            }
                            current_block = 17607097715439221970;
                        } else if 0xc0 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int
                        {
                            match *p as ::core::ffi::c_int {
                                192 => {
                                    ret = msgpack_unserialize_nil(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 17607097715439221970;
                                }
                                194 => {
                                    ret = msgpack_unserialize_false(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 17607097715439221970;
                                }
                                195 => {
                                    ret = msgpack_unserialize_true(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 17607097715439221970;
                                }
                                196 | 197 | 198 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                }
                                199 | 200 | 201 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << ((*p as ::core::ffi::c_uint)
                                            .wrapping_add(1 as ::core::ffi::c_uint)
                                            & 0x3 as ::core::ffi::c_uint)) as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                }
                                202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210
                                | 211 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                }
                                212 | 213 | 214 | 215 => {
                                    trail = (((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                    } else {
                                        cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 8278798967076528815;
                                    }
                                }
                                216 => {
                                    trail = (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                    } else {
                                        cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 8278798967076528815;
                                    }
                                }
                                217 | 218 | 219 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                }
                                220 | 221 | 222 | 223 => {
                                    trail = (2 as ::core::ffi::c_uint)
                                        << (*p as ::core::ffi::c_uint & 0x1 as ::core::ffi::c_uint);
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                }
                                _ => {
                                    ret = MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                                    break;
                                }
                            }
                        } else if 0xa0 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int
                        {
                            trail = *p as ::core::ffi::c_uint
                                & 0x1f as ::core::ffi::c_uint;
                            if trail == 0 as ::core::ffi::c_uint {
                                current_block = 14335350322450964482;
                            } else {
                                cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                    as ::core::ffi::c_uint;
                                current_block = 8278798967076528815;
                            }
                        } else if 0x90 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int
                        {
                            if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                break;
                            } else {
                                ret = msgpack_unserialize_array(
                                    user,
                                    *p as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint,
                                    &raw mut (*stack.offset(top as isize)).obj,
                                );
                                if ret < 0 as ::core::ffi::c_int {
                                    break;
                                }
                                if *p as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint
                                    == 0 as ::core::ffi::c_uint
                                {
                                    obj = (*stack.offset(top as isize)).obj;
                                    current_block = 17607097715439221970;
                                } else {
                                    (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                        as ::core::ffi::c_int as ::core::ffi::c_uint;
                                    (*stack.offset(top as isize)).count = (*p
                                        as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                                        as size_t;
                                    top = top.wrapping_add(1);
                                    current_block = 14122660910517400424;
                                }
                            }
                        } else if 0x80 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int
                        {
                            if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                break;
                            } else {
                                ret = msgpack_unserialize_map(
                                    user,
                                    *p as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint,
                                    &raw mut (*stack.offset(top as isize)).obj,
                                );
                                if ret < 0 as ::core::ffi::c_int {
                                    break;
                                }
                                if *p as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint
                                    == 0 as ::core::ffi::c_uint
                                {
                                    obj = (*stack.offset(top as isize)).obj;
                                    current_block = 17607097715439221970;
                                } else {
                                    (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                        as ::core::ffi::c_int as ::core::ffi::c_uint;
                                    (*stack.offset(top as isize)).count = (*p
                                        as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                                        as size_t;
                                    top = top.wrapping_add(1);
                                    current_block = 14122660910517400424;
                                }
                            }
                        } else {
                            ret = MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                            break;
                        }
                    }
                    _ => {
                        current_block = 2437375716658824155;
                    }
                }
                loop {
                    match current_block {
                        8278798967076528815 => {
                            p = p.offset(1);
                            current_block = 2437375716658824155;
                        }
                        14122660910517400424 => {
                            cs = MSGPACK_CS_HEADER as ::core::ffi::c_int
                                as ::core::ffi::c_uint;
                            p = p.offset(1);
                            if p != pe {
                                current_block = 11006700562992250127;
                                break;
                            } else {
                                current_block = 13755720822530626890;
                                break;
                            }
                        }
                        2437375716658824155 => {
                            if (pe.offset_from(p) as ::core::ffi::c_long as size_t)
                                < trail as size_t
                            {
                                current_block = 13755720822530626890;
                                break;
                            }
                            n = p as *const ::core::ffi::c_void;
                            p = p
                                .offset(
                                    trail.wrapping_sub(1 as ::core::ffi::c_uint) as isize,
                                );
                            match cs {
                                10 => {
                                    let mut mem: C2RustUnnamed_20 = C2RustUnnamed_20 { i: 0 };
                                    memcpy(
                                        &raw mut mem.i as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    mem.i = __bswap_32(mem.i);
                                    ret = msgpack_unserialize_float(user, mem.f, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                11 => {
                                    let mut mem_0: C2RustUnnamed_19 = C2RustUnnamed_19 { i: 0 };
                                    memcpy(
                                        &raw mut mem_0.i as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint64_t>() as size_t,
                                    );
                                    mem_0.i = __bswap_64(mem_0.i);
                                    ret = msgpack_unserialize_double(
                                        user,
                                        mem_0.f,
                                        &raw mut obj,
                                    );
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                12 => {
                                    ret = msgpack_unserialize_uint8(
                                        user,
                                        *(n as *mut uint8_t),
                                        &raw mut obj,
                                    );
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                13 => {
                                    let mut tmp: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp = __bswap_16(tmp);
                                    ret = msgpack_unserialize_uint16(user, tmp, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                14 => {
                                    let mut tmp_0: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_0 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_0 = __bswap_32(tmp_0);
                                    ret = msgpack_unserialize_uint32(user, tmp_0, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                15 => {
                                    let mut tmp_1: uint64_t = 0;
                                    memcpy(
                                        &raw mut tmp_1 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint64_t>() as size_t,
                                    );
                                    tmp_1 = __bswap_64(tmp_1);
                                    ret = msgpack_unserialize_uint64(user, tmp_1, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                16 => {
                                    ret = msgpack_unserialize_int8(
                                        user,
                                        *(n as *mut int8_t),
                                        &raw mut obj,
                                    );
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                17 => {
                                    let mut tmp_2: int16_t = 0;
                                    memcpy(
                                        &raw mut tmp_2 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<int16_t>() as size_t,
                                    );
                                    tmp_2 = __bswap_16(tmp_2 as __uint16_t) as int16_t;
                                    ret = msgpack_unserialize_int16(user, tmp_2, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                18 => {
                                    let mut tmp_3: int32_t = 0;
                                    memcpy(
                                        &raw mut tmp_3 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<int32_t>() as size_t,
                                    );
                                    tmp_3 = __bswap_32(tmp_3 as __uint32_t) as int32_t;
                                    ret = msgpack_unserialize_int32(user, tmp_3, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                19 => {
                                    let mut tmp_4: int64_t = 0;
                                    memcpy(
                                        &raw mut tmp_4 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<int64_t>() as size_t,
                                    );
                                    tmp_4 = __bswap_64(tmp_4 as __uint64_t) as int64_t;
                                    ret = msgpack_unserialize_int64(user, tmp_4, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break '__out;
                                    } else {
                                        current_block = 17607097715439221970;
                                        continue;
                                    }
                                }
                                20 => {
                                    trail = (1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                21 => {
                                    trail = (2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                22 => {
                                    trail = (4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                23 => {
                                    trail = (8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                24 => {
                                    trail = (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                25 => {
                                    trail = *(n as *mut uint8_t) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 14335350322450964482;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                4 => {
                                    trail = *(n as *mut uint8_t) as ::core::ffi::c_uint;
                                    if !(trail == 0 as ::core::ffi::c_uint) {
                                        cs = MSGPACK_ACS_BIN_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 8278798967076528815;
                                        continue;
                                    }
                                }
                                7 => {
                                    trail = (*(n as *mut uint8_t) as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                26 => {
                                    let mut tmp_5: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp_5 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp_5 = __bswap_16(tmp_5);
                                    trail = tmp_5 as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 14335350322450964482;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                5 => {
                                    let mut tmp_6: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp_6 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp_6 = __bswap_16(tmp_6);
                                    trail = tmp_6 as ::core::ffi::c_uint;
                                    if !(trail == 0 as ::core::ffi::c_uint) {
                                        cs = MSGPACK_ACS_BIN_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 8278798967076528815;
                                        continue;
                                    }
                                }
                                8 => {
                                    let mut tmp_7: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp_7 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp_7 = __bswap_16(tmp_7);
                                    trail = (tmp_7 as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                27 => {
                                    let mut tmp_8: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_8 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_8 = __bswap_32(tmp_8);
                                    trail = tmp_8 as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 14335350322450964482;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                6 => {
                                    let mut tmp_9: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_9 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_9 = __bswap_32(tmp_9);
                                    trail = tmp_9 as ::core::ffi::c_uint;
                                    if !(trail == 0 as ::core::ffi::c_uint) {
                                        cs = MSGPACK_ACS_BIN_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 8278798967076528815;
                                        continue;
                                    }
                                }
                                9 => {
                                    let mut tmp_10: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_10 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_10 = __bswap_32(tmp_10);
                                    trail = tmp_10.wrapping_add(1 as uint32_t)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 10566092770977151102;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 8278798967076528815;
                                    continue;
                                }
                                32 => {
                                    current_block = 14335350322450964482;
                                    continue;
                                }
                                33 => {}
                                34 => {
                                    current_block = 10566092770977151102;
                                    continue;
                                }
                                28 => {
                                    let mut tmp_11: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp_11 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp_11 = __bswap_16(tmp_11);
                                    if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                        ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                        break '__out;
                                    } else {
                                        ret = msgpack_unserialize_array(
                                            user,
                                            tmp_11 as ::core::ffi::c_uint,
                                            &raw mut (*stack.offset(top as isize)).obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        if tmp_11 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                                            obj = (*stack.offset(top as isize)).obj;
                                            current_block = 17607097715439221970;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_11 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 14122660910517400424;
                                            continue;
                                        }
                                    }
                                }
                                29 => {
                                    let mut tmp_12: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_12 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_12 = __bswap_32(tmp_12);
                                    if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                        ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                        break '__out;
                                    } else {
                                        ret = msgpack_unserialize_array(
                                            user,
                                            tmp_12 as ::core::ffi::c_uint,
                                            &raw mut (*stack.offset(top as isize)).obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        if tmp_12 == 0 as uint32_t {
                                            obj = (*stack.offset(top as isize)).obj;
                                            current_block = 17607097715439221970;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_12 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 14122660910517400424;
                                            continue;
                                        }
                                    }
                                }
                                30 => {
                                    let mut tmp_13: uint16_t = 0;
                                    memcpy(
                                        &raw mut tmp_13 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint16_t>() as size_t,
                                    );
                                    tmp_13 = __bswap_16(tmp_13);
                                    if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                        ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                        break '__out;
                                    } else {
                                        ret = msgpack_unserialize_map(
                                            user,
                                            tmp_13 as ::core::ffi::c_uint,
                                            &raw mut (*stack.offset(top as isize)).obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        if tmp_13 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                                            obj = (*stack.offset(top as isize)).obj;
                                            current_block = 17607097715439221970;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_13 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 14122660910517400424;
                                            continue;
                                        }
                                    }
                                }
                                31 => {
                                    let mut tmp_14: uint32_t = 0;
                                    memcpy(
                                        &raw mut tmp_14 as *mut ::core::ffi::c_void,
                                        n,
                                        ::core::mem::size_of::<uint32_t>() as size_t,
                                    );
                                    tmp_14 = __bswap_32(tmp_14);
                                    if top >= MSGPACK_EMBED_STACK_SIZE as ::core::ffi::c_uint {
                                        ret = MSGPACK_UNPACK_NOMEM_ERROR as ::core::ffi::c_int;
                                        break '__out;
                                    } else {
                                        ret = msgpack_unserialize_map(
                                            user,
                                            tmp_14 as ::core::ffi::c_uint,
                                            &raw mut (*stack.offset(top as isize)).obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        if tmp_14 == 0 as uint32_t {
                                            obj = (*stack.offset(top as isize)).obj;
                                            current_block = 17607097715439221970;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_14 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 14122660910517400424;
                                            continue;
                                        }
                                    }
                                }
                                _ => {
                                    ret = MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                                    break '__out;
                                }
                            }
                            ret = msgpack_unserialize_str(
                                user,
                                data,
                                n as *const ::core::ffi::c_char,
                                trail,
                                &raw mut obj,
                            );
                            if ret < 0 as ::core::ffi::c_int {
                                break '__out;
                            } else {
                                current_block = 17607097715439221970;
                            }
                        }
                        10566092770977151102 => {
                            ret = msgpack_unserialize_ext(
                                user,
                                data,
                                n as *const ::core::ffi::c_char,
                                trail,
                                &raw mut obj,
                            );
                            if ret < 0 as ::core::ffi::c_int {
                                break '__out;
                            } else {
                                current_block = 17607097715439221970;
                            }
                        }
                        14335350322450964482 => {
                            ret = msgpack_unserialize_str(
                                user,
                                data,
                                n as *const ::core::ffi::c_char,
                                trail,
                                &raw mut obj,
                            );
                            if ret < 0 as ::core::ffi::c_int {
                                break '__out;
                            } else {
                                current_block = 17607097715439221970;
                            }
                        }
                        _ => {
                            if top == 0 as ::core::ffi::c_uint {
                                let ref mut fresh0 = (*stack
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .obj;
                                *fresh0 = obj;
                                p = p.offset(1);
                                ret = 1 as ::core::ffi::c_int;
                                break '__out;
                            } else {
                                c = stack
                                    .offset(top.wrapping_sub(1 as ::core::ffi::c_uint) as isize)
                                    as *mut msgpack_unpack_stack;
                                match (*c).ct {
                                    0 => {
                                        ret = msgpack_unserialize_array_item(
                                            user,
                                            &raw mut (*c).obj,
                                            obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        (*c).count = (*c).count.wrapping_sub(1);
                                        if !((*c).count == 0 as size_t) {
                                            current_block = 14122660910517400424;
                                            continue;
                                        }
                                        obj = (*c).obj;
                                        top = top.wrapping_sub(1);
                                        current_block = 17607097715439221970;
                                    }
                                    1 => {
                                        (*c).map_key = obj;
                                        (*c).ct = MSGPACK_CT_MAP_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 14122660910517400424;
                                    }
                                    2 => {
                                        ret = msgpack_unserialize_map_item(
                                            user,
                                            &raw mut (*c).obj,
                                            (*c).map_key,
                                            obj,
                                        );
                                        if ret < 0 as ::core::ffi::c_int {
                                            break '__out;
                                        }
                                        (*c).count = (*c).count.wrapping_sub(1);
                                        if (*c).count == 0 as size_t {
                                            obj = (*c).obj;
                                            top = top.wrapping_sub(1);
                                            current_block = 17607097715439221970;
                                        } else {
                                            (*c).ct = MSGPACK_CT_MAP_KEY as ::core::ffi::c_int
                                                as ::core::ffi::c_uint;
                                            current_block = 14122660910517400424;
                                        }
                                    }
                                    _ => {
                                        ret = MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                                        break '__out;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (*ctx).cs = cs;
    (*ctx).trail = trail;
    (*ctx).top = top;
    *off = p.offset_from(data as *const ::core::ffi::c_uchar) as ::core::ffi::c_long
        as size_t;
    return ret;
}
#[inline]
unsafe extern "C" fn msgpack_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_msgpack_base_t {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_msgpack_base_t;
}
#[inline]
unsafe extern "C" fn msgpack_unpacker_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_msgpack_unpacker_t {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(41104 as ::core::ffi::c_ulong as isize))
        as *mut php_msgpack_unpacker_t;
}
static mut msgpack_ce: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
#[no_mangle]
pub static mut msgpack_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
static mut arginfo_msgpack_base___construct: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_base_setOption: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_msgpack_base_pack: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_base_unpack: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_msgpack_base_unpacker: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut msgpack_base_methods: [zend_function_entry; 6] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut msgpack_unpacker_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut msgpack_unpacker_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
static mut arginfo_msgpack_unpacker___construct: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_unpacker___destruct: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_msgpack_unpacker_setOption: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_msgpack_unpacker_feed: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_unpacker_execute: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_msgpack_unpacker_data: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_unpacker_reset: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut msgpack_unpacker_methods: [zend_function_entry; 8] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
#[no_mangle]
pub unsafe extern "C" fn php_msgpack_base_new(
    mut ce: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_msgpack_base_t = _ecalloc(
        1 as size_t,
        (::core::mem::size_of::<php_msgpack_base_t>() as size_t)
            .wrapping_add(zend_object_properties_size(ce)),
    ) as *mut php_msgpack_base_t;
    zend_object_std_init(&raw mut (*intern).object, ce);
    object_properties_init(&raw mut (*intern).object, ce);
    (*intern).object.handlers = &raw mut msgpack_handlers;
    return &raw mut (*intern).object;
}
unsafe extern "C" fn php_msgpack_base_free(mut object: *mut zend_object) {
    let mut intern: *mut php_msgpack_base_t = msgpack_base_fetch_object(object);
    if intern.is_null() {
        return;
    }
    zend_object_std_dtor(&raw mut (*intern).object);
}
#[no_mangle]
pub unsafe extern "C" fn php_msgpack_unpacker_new(
    mut ce: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_msgpack_unpacker_t = _ecalloc(
        1 as size_t,
        (::core::mem::size_of::<php_msgpack_unpacker_t>() as size_t)
            .wrapping_add(zend_object_properties_size(ce)),
    ) as *mut php_msgpack_unpacker_t;
    zend_object_std_init(&raw mut (*intern).object, ce);
    object_properties_init(&raw mut (*intern).object, ce);
    (*intern).object.handlers = &raw mut msgpack_unpacker_handlers;
    return &raw mut (*intern).object;
}
unsafe extern "C" fn php_msgpack_unpacker_free(mut object: *mut zend_object) {
    let mut intern: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(object);
    if intern.is_null() {
        return;
    }
    zend_object_std_dtor(&raw mut (*intern).object);
}
unsafe extern "C" fn zim_msgpack___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut php_only: zend_bool = msgpack_globals.php_only;
    let mut assoc: zend_bool = msgpack_globals.assoc;
    let mut force_f32: zend_bool = msgpack_globals.force_f32;
    let mut base: *mut php_msgpack_base_t = msgpack_base_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut php_only,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*base).php_only = php_only as ::core::ffi::c_long;
    (*base).assoc = assoc;
    (*base).force_f32 = force_f32;
}
unsafe extern "C" fn zim_msgpack_setOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut option: zend_long = 0;
    let mut base: *mut php_msgpack_base_t = msgpack_base_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut option,
        &raw mut value,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match option {
        -1001 => {
            (*base).php_only = i_zend_is_true(value) as ::core::ffi::c_long;
        }
        -1002 => {
            (*base).assoc = i_zend_is_true(value) as zend_bool;
        }
        -1003 => {
            (*base).force_f32 = i_zend_is_true(value) as zend_bool;
        }
        _ => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (MessagePack::setOption) error setting msgpack option\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn zim_msgpack_pack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut php_only: ::core::ffi::c_int = msgpack_globals.php_only
        as ::core::ffi::c_int;
    let mut assoc: zend_bool = msgpack_globals.assoc;
    let mut force_f32: zend_bool = msgpack_globals.force_f32;
    let mut base: *mut php_msgpack_base_t = msgpack_base_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut parameter,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    msgpack_globals.php_only = (*base).php_only != 0;
    msgpack_globals.assoc = (*base).assoc;
    msgpack_globals.force_f32 = (*base).force_f32;
    php_msgpack_serialize(&raw mut buf, parameter);
    msgpack_globals.php_only = php_only != 0;
    msgpack_globals.assoc = assoc;
    msgpack_globals.force_f32 = force_f32;
    if !buf.s.is_null() {
        smart_str_0(&raw mut buf);
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = buf.s;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
            & IS_STR_INTERNED as uint32_t != 0
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
unsafe extern "C" fn zim_msgpack_unpack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_only: zend_bool = msgpack_globals.php_only;
    let mut assoc: zend_bool = msgpack_globals.assoc;
    let mut base: *mut php_msgpack_base_t = msgpack_base_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
        &raw mut object,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if str.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    msgpack_globals.php_only = (*base).php_only != 0;
    msgpack_globals.assoc = (*base).assoc;
    if object.is_null() {
        php_msgpack_unserialize(
            return_value,
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
        );
    } else {
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        php_msgpack_unserialize(
            &raw mut zv,
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
        );
        if msgpack_convert_template(return_value, object, &raw mut zv)
            != SUCCESS as ::core::ffi::c_int
        {
            (*return_value).u1.type_info = IS_NULL as uint32_t;
        }
        zval_ptr_dtor(&raw mut zv);
    }
    msgpack_globals.php_only = php_only;
    msgpack_globals.assoc = assoc;
}
unsafe extern "C" fn zim_msgpack_unpacker(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut func_name: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut construct_return: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut base: *mut php_msgpack_base_t = msgpack_base_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    args[0 as ::core::ffi::c_int as usize].u1.type_info = (if (*base).php_only != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    let mut _s: *const ::core::ffi::c_char = b"__construct\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut __z: *mut zval = &raw mut func_name;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    object_init_ex(return_value, msgpack_unpacker_ce);
    _call_user_function_impl(
        return_value,
        &raw mut func_name,
        &raw mut construct_return,
        1 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(&raw mut func_name);
}
unsafe extern "C" fn zim_msgpack_unpacker___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut php_only: zend_bool = msgpack_globals.php_only;
    let mut assoc: zend_bool = msgpack_globals.assoc;
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut php_only,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*unpacker).php_only = php_only as ::core::ffi::c_long;
    (*unpacker).assoc = assoc;
    (*unpacker).buffer.s = ::core::ptr::null_mut::<zend_string>();
    (*unpacker).buffer.a = 0 as size_t;
    (*unpacker).offset = 0 as ::core::ffi::c_long;
    (*unpacker).finished = 0 as ::core::ffi::c_int != 0;
    (*unpacker).error = 0 as ::core::ffi::c_int;
    msgpack_unserialize_init(&raw mut (*unpacker).mp);
}
unsafe extern "C" fn zim_msgpack_unpacker___destruct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    smart_str_free(&raw mut (*unpacker).buffer);
    zval_ptr_dtor(&raw mut (*unpacker).retval);
    msgpack_unserialize_var_destroy(
        &raw mut (*unpacker).mp.user.var_hash,
        (*unpacker).error != 0,
    );
}
unsafe extern "C" fn zim_msgpack_unpacker_setOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut option: zend_long = 0;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut option,
        &raw mut value,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match option {
        -1001 => {
            (*unpacker).php_only = i_zend_is_true(value) as ::core::ffi::c_long;
        }
        -1002 => {
            (*unpacker).assoc = i_zend_is_true(value) as zend_bool;
        }
        _ => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (MessagePackUnpacker::setOption) error setting msgpack option\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn zim_msgpack_unpacker_feed(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if str.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    smart_str_appendl(
        &raw mut (*unpacker).buffer,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn zim_msgpack_unpacker_execute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: size_t = 0;
    let mut off: size_t = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: ::core::ffi::c_int = 0;
    let mut error_display: ::core::ffi::c_int = msgpack_globals.error_display
        as ::core::ffi::c_int;
    let mut php_only: ::core::ffi::c_int = msgpack_globals.php_only
        as ::core::ffi::c_int;
    let mut assoc: zend_bool = msgpack_globals.assoc;
    let mut offset: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|Sz/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut str,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !str.is_null() {
        data = &raw mut (*str).val as *mut ::core::ffi::c_char;
        len = (*str).len;
        if !offset.is_null()
            && (zval_get_type(offset) as ::core::ffi::c_int == IS_LONG
                || zval_get_type(offset) as ::core::ffi::c_int == IS_DOUBLE)
        {
            off = (*offset).value.lval as size_t;
        } else {
            off = 0 as size_t;
        }
    } else if !(*unpacker).buffer.s.is_null() {
        data = &raw mut (*(*unpacker).buffer.s).val as *mut ::core::ffi::c_char;
        len = (*(*unpacker).buffer.s).len;
        off = (*unpacker).offset as size_t;
    } else {
        data = ::core::ptr::null_mut::<::core::ffi::c_char>();
        len = 0 as size_t;
        off = 0 as size_t;
    }
    if (*unpacker).finished {
        msgpack_unserialize_var_destroy(
            &raw mut (*unpacker).mp.user.var_hash,
            (*unpacker).error != 0,
        );
        (*unpacker).error = 0 as ::core::ffi::c_int;
        msgpack_unserialize_init(&raw mut (*unpacker).mp);
    }
    (*unpacker).mp.user.retval = &raw mut (*unpacker).retval;
    (*unpacker).mp.user.eof = data.offset(len as isize);
    msgpack_globals.error_display = 0 as ::core::ffi::c_int != 0;
    msgpack_globals.php_only = (*unpacker).php_only != 0;
    msgpack_globals.assoc = (*unpacker).assoc;
    ret = msgpack_unserialize_execute(&raw mut (*unpacker).mp, data, len, &raw mut off);
    msgpack_globals.error_display = error_display != 0;
    msgpack_globals.php_only = php_only != 0;
    msgpack_globals.assoc = assoc;
    if !str.is_null() {
        if !offset.is_null() {
            let mut __z: *mut zval = offset;
            (*__z).value.lval = off as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
    } else {
        (*unpacker).offset = off as ::core::ffi::c_long;
    }
    match ret {
        1 | 2 => {
            (*unpacker).finished = 1 as ::core::ffi::c_int != 0;
            (*unpacker).error = 0 as ::core::ffi::c_int;
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        _ => {
            (*unpacker).error = 1 as ::core::ffi::c_int;
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    };
}
unsafe extern "C" fn zim_msgpack_unpacker_data(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut object,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (*unpacker).finished {
        if object.is_null() {
            let mut _z1: *mut zval = return_value;
            let mut _z2: *const zval = &raw mut (*unpacker).retval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        } else {
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _z1_0: *mut zval = &raw mut zv;
            let mut _z2_0: *const zval = &raw mut (*unpacker).retval;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if msgpack_convert_object(return_value, object, &raw mut zv)
                != SUCCESS as ::core::ffi::c_int
            {
                zval_ptr_dtor(&raw mut zv);
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
            zval_ptr_dtor(&raw mut zv);
        }
        (*unpacker).retval.u1.type_info = IS_UNDEF as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    zim_msgpack_unpacker_reset(execute_data, return_value);
}
unsafe extern "C" fn zim_msgpack_unpacker_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buffer: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut unpacker: *mut php_msgpack_unpacker_t = msgpack_unpacker_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !(*unpacker).buffer.s.is_null()
        && (*(*unpacker).buffer.s).len > (*unpacker).offset as size_t
    {
        smart_str_appendl(
            &raw mut buffer,
            (&raw mut (*(*unpacker).buffer.s).val as *mut ::core::ffi::c_char)
                .offset((*unpacker).offset as isize),
            (*(*unpacker).buffer.s).len.wrapping_sub((*unpacker).offset as size_t),
        );
    }
    smart_str_free(&raw mut (*unpacker).buffer);
    (*unpacker).buffer.s = ::core::ptr::null_mut::<zend_string>();
    (*unpacker).buffer.a = 0 as size_t;
    (*unpacker).offset = 0 as ::core::ffi::c_long;
    (*unpacker).finished = 0 as ::core::ffi::c_int != 0;
    if !buffer.s.is_null() {
        smart_str_appendl(
            &raw mut (*unpacker).buffer,
            &raw mut (*buffer.s).val as *mut ::core::ffi::c_char,
            (*buffer.s).len,
        );
    }
    smart_str_free(&raw mut buffer);
    msgpack_unserialize_var_destroy(
        &raw mut (*unpacker).mp.user.var_hash,
        (*unpacker).error != 0,
    );
    (*unpacker).error = 0 as ::core::ffi::c_int;
    msgpack_unserialize_init(&raw mut (*unpacker).mp);
}
#[no_mangle]
pub unsafe extern "C" fn msgpack_init_class() {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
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
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"MessagePack\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"MessagePack\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw mut msgpack_base_methods
        as *mut zend_function_entry;
    msgpack_ce = zend_register_internal_class(&raw mut ce);
    (*msgpack_ce).c2rust_unnamed_0.create_object = Some(
        php_msgpack_base_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    memcpy(
        &raw mut msgpack_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    msgpack_handlers.offset = 16 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    msgpack_handlers.free_obj = Some(
        php_msgpack_base_free as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    zend_declare_class_constant_long(
        msgpack_ce,
        b"OPT_PHPONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSGPACK_CLASS_OPT_PHPONLY as zend_long,
    );
    zend_declare_class_constant_long(
        msgpack_ce,
        b"OPT_ASSOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSGPACK_CLASS_OPT_ASSOC as zend_long,
    );
    zend_declare_class_constant_long(
        msgpack_ce,
        b"OPT_FORCE_F32\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSGPACK_CLASS_OPT_FORCE_F32 as zend_long,
    );
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"MessagePackUnpacker\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"MessagePackUnpacker\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw mut msgpack_unpacker_methods
        as *mut zend_function_entry;
    msgpack_unpacker_ce = zend_register_internal_class(&raw mut ce);
    (*msgpack_unpacker_ce).c2rust_unnamed_0.create_object = Some(
        php_msgpack_unpacker_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    memcpy(
        &raw mut msgpack_unpacker_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    msgpack_unpacker_handlers.offset = 41104 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    msgpack_unpacker_handlers.free_obj = Some(
        php_msgpack_unpacker_free as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    msgpack_unpacker_handlers.clone_obj = None;
}
pub const MSGPACK_CLASS_OPT_PHPONLY: ::core::ffi::c_int = -(1001 as ::core::ffi::c_int);
pub const MSGPACK_CLASS_OPT_ASSOC: ::core::ffi::c_int = -(1002 as ::core::ffi::c_int);
pub const MSGPACK_CLASS_OPT_FORCE_F32: ::core::ffi::c_int = -(1003
    as ::core::ffi::c_int);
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
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    msgpack_unpacker_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker___destruct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker___destruct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setOption\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker_setOption
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker_setOption
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"feed\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker_feed
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker_feed
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"execute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker_execute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker_execute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker_data
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker_data
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"reset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker_reset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unpacker_reset
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker_reset = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker_data = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker_execute = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"offset\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker_feed = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker_setOption = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker___destruct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_unpacker___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"opt\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    msgpack_base_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_base___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setOption\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_setOption
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_base_setOption
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"pack\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_pack
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_base_pack
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unpack\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpack
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_base_unpack
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unpacker\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_msgpack_unpacker
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_base_unpacker
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_base_unpacker = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_base_unpack = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_base_pack = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_base_setOption = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_msgpack_base___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"opt\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
