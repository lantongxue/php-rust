#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_unserialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn display_ini_entries(module: *mut zend_module_entry);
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
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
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
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_get_constant(name: *mut zend_string) -> *mut zval;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut core_globals: _php_core_globals;
    fn php_add_session_var(name: *mut zend_string);
    fn php_set_session_var(
        name: *mut zend_string,
        state_val: *mut zval,
        var_hash: *mut php_unserialize_data_t,
    ) -> *mut zval;
    fn php_session_register_serializer(
        name: *const ::core::ffi::c_char,
        encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
        decode: Option<
            unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
        >,
    ) -> zend_result;
    static mut ps_globals: zend_ps_globals;
    fn msgpack_serialize_var_init(var_hash: *mut msgpack_serialize_data_t);
    fn msgpack_serialize_var_destroy(var_hash: *mut msgpack_serialize_data_t);
    fn msgpack_serialize_zval(
        buf: *mut smart_str,
        val: *mut zval,
        var_hash: *mut HashTable,
    );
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
    fn msgpack_init_class();
    fn msgpack_convert_template(
        return_value: *mut zval,
        tpl: *mut zval,
        value: *mut zval,
    ) -> ::core::ffi::c_int;
}
pub type __uint128_t = u128;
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
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_function_entry = _zend_function_entry;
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
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub type php_random_uint128_t = __uint128_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_status_state_pcgoneseq128xslrr64 {
    pub state: php_random_uint128_t,
}
pub type php_random_status_state_pcgoneseq128xslrr64 = _php_random_status_state_pcgoneseq128xslrr64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_result {
    pub result: uint64_t,
    pub size: size_t,
}
pub type php_random_result = _php_random_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo {
    pub state_size: size_t,
    pub generate: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> php_random_result,
    >,
    pub range: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, zend_long, zend_long) -> zend_long,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
}
pub type php_random_algo = _php_random_algo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo_with_state {
    pub algo: *const php_random_algo,
    pub state: *mut ::core::ffi::c_void,
}
pub type php_random_algo_with_state = _php_random_algo_with_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_module_struct {
    pub s_name: *const ::core::ffi::c_char,
    pub s_open: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub s_close: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
    >,
    pub s_read: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_write: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_destroy: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_gc: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            zend_long,
            *mut zend_long,
        ) -> zend_long,
    >,
    pub s_create_sid: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> *mut zend_string,
    >,
    pub s_validate_sid: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_update_timestamp: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
}
pub type ps_module = ps_module_struct;
pub type php_session_status = ::core::ffi::c_uint;
pub const php_session_active: php_session_status = 2;
pub const php_session_none: php_session_status = 1;
pub const php_session_disabled: php_session_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_session_rfc1867_progress {
    pub sid: zval,
    pub key: smart_str,
    pub update_step: zend_long,
    pub next_update: zend_long,
    pub next_update_time: ::core::ffi::c_double,
    pub cancel_upload: bool,
    pub apply_trans_sid: bool,
    pub content_length: size_t,
    pub data: zval,
    pub files: zval,
    pub post_bytes_processed: *mut zval,
    pub current_file_bytes_processed: *mut zval,
    pub current_file: zval,
}
pub type php_session_rfc1867_progress = _php_session_rfc1867_progress;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_ps_globals {
    pub save_path: *mut zend_string,
    pub session_name: *mut zend_string,
    pub id: *mut zend_string,
    pub extern_referer_chk: *mut ::core::ffi::c_char,
    pub cache_limiter: *mut zend_string,
    pub cookie_lifetime: zend_long,
    pub cookie_path: *mut zend_string,
    pub cookie_domain: *mut zend_string,
    pub cookie_samesite: *mut zend_string,
    pub cookie_secure: bool,
    pub cookie_httponly: bool,
    pub cookie_partitioned: bool,
    pub mod_0: *const ps_module,
    pub default_mod: *const ps_module,
    pub mod_data: *mut ::core::ffi::c_void,
    pub session_status: php_session_status,
    pub session_started_filename: *mut zend_string,
    pub session_started_lineno: uint32_t,
    pub module_number: ::core::ffi::c_int,
    pub random_state: php_random_status_state_pcgoneseq128xslrr64,
    pub random: php_random_algo_with_state,
    pub gc_probability: zend_long,
    pub gc_divisor: zend_long,
    pub gc_maxlifetime: zend_long,
    pub cache_expire: zend_long,
    pub mod_user_names: C2RustUnnamed_15,
    pub mod_user_class_name: *mut zend_string,
    pub mod_user_implemented: bool,
    pub mod_user_is_open: bool,
    pub auto_start: bool,
    pub use_cookies: bool,
    pub use_only_cookies: bool,
    pub use_trans_sid: bool,
    pub send_cookie: bool,
    pub define_sid: bool,
    pub serializer: *const ps_serializer_struct,
    pub http_session_vars: zval,
    pub sid_length: zend_long,
    pub sid_bits_per_character: zend_long,
    pub rfc1867_progress: *mut php_session_rfc1867_progress,
    pub rfc1867_prefix: *mut zend_string,
    pub rfc1867_name: *mut zend_string,
    pub rfc1867_freq: zend_long,
    pub rfc1867_min_freq: ::core::ffi::c_double,
    pub rfc1867_enabled: bool,
    pub rfc1867_cleanup: bool,
    pub use_strict_mode: bool,
    pub lazy_write: bool,
    pub in_save_handler: bool,
    pub set_handler: bool,
    pub random_seeded: bool,
    pub session_vars: *mut zend_string,
    pub in_rfc1867_update: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_serializer_struct {
    pub name: *const ::core::ffi::c_char,
    pub encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
    pub decode: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub ps_open: zval,
    pub ps_close: zval,
    pub ps_read: zval,
    pub ps_write: zval,
    pub ps_destroy: zval,
    pub ps_gc: zval,
    pub ps_create_sid: zval,
    pub ps_validate_sid: zval,
    pub ps_update_timestamp: zval,
}
pub type php_ps_globals = _php_ps_globals;
pub type zend_ps_globals = php_ps_globals;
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
pub type apc_register_serializer_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        apc_serialize_t,
        apc_unserialize_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
pub type msgpack_unpack_t = msgpack_unpack_context;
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
pub struct msgpack_unpack_stack {
    pub obj: *mut zval,
    pub count: size_t,
    pub ct: ::core::ffi::c_uint,
    pub map_key: *mut zval,
}
pub type zend_msgpack_globals = _zend_msgpack_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_msgpack_globals {
    pub error_display: zend_bool,
    pub php_only: zend_bool,
    pub assoc: zend_bool,
    pub illegal_key_insert: zend_bool,
    pub use_str8_serialization: zend_bool,
    pub force_f32: zend_bool,
    pub serialize: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub var_hash: *mut ::core::ffi::c_void,
    pub level: ::core::ffi::c_uint,
}
pub const MSGPACK_UNPACK_SUCCESS: C2RustUnnamed_21 = 2;
pub const MSGPACK_UNPACK_EXTRA_BYTES: C2RustUnnamed_21 = 1;
pub const MSGPACK_UNPACK_CONTINUE: C2RustUnnamed_21 = 0;
pub const MSGPACK_UNPACK_PARSE_ERROR: C2RustUnnamed_21 = -1;
pub const MSGPACK_UNPACK_NOMEM_ERROR: C2RustUnnamed_21 = -2;
pub const MSGPACK_CS_HEADER: C2RustUnnamed_19 = 0;
pub const MSGPACK_CT_MAP_KEY: C2RustUnnamed_20 = 1;
pub const MSGPACK_CT_MAP_VALUE: C2RustUnnamed_20 = 2;
pub const MSGPACK_CT_ARRAY_ITEM: C2RustUnnamed_20 = 0;
pub const MSGPACK_CS_MAP_32: C2RustUnnamed_19 = 31;
pub const MSGPACK_CS_MAP_16: C2RustUnnamed_19 = 30;
pub const MSGPACK_CS_ARRAY_32: C2RustUnnamed_19 = 29;
pub const MSGPACK_CS_ARRAY_16: C2RustUnnamed_19 = 28;
pub const MSGPACK_ACS_EXT_VALUE: C2RustUnnamed_19 = 34;
pub const MSGPACK_ACS_BIN_VALUE: C2RustUnnamed_19 = 33;
pub const MSGPACK_ACS_STR_VALUE: C2RustUnnamed_19 = 32;
pub const MSGPACK_CS_EXT_32: C2RustUnnamed_19 = 9;
pub const MSGPACK_CS_BIN_32: C2RustUnnamed_19 = 6;
pub const MSGPACK_CS_STR_32: C2RustUnnamed_19 = 27;
pub const MSGPACK_CS_EXT_16: C2RustUnnamed_19 = 8;
pub const MSGPACK_CS_BIN_16: C2RustUnnamed_19 = 5;
pub const MSGPACK_CS_STR_16: C2RustUnnamed_19 = 26;
pub const MSGPACK_CS_EXT_8: C2RustUnnamed_19 = 7;
pub const MSGPACK_CS_BIN_8: C2RustUnnamed_19 = 4;
pub const MSGPACK_CS_STR_8: C2RustUnnamed_19 = 25;
pub const MSGPACK_CS_FIXEXT_16: C2RustUnnamed_19 = 24;
pub const MSGPACK_CS_FIXEXT_8: C2RustUnnamed_19 = 23;
pub const MSGPACK_CS_FIXEXT_4: C2RustUnnamed_19 = 22;
pub const MSGPACK_CS_FIXEXT_2: C2RustUnnamed_19 = 21;
pub const MSGPACK_CS_FIXEXT_1: C2RustUnnamed_19 = 20;
pub const MSGPACK_CS_INT_64: C2RustUnnamed_19 = 19;
pub const MSGPACK_CS_INT_32: C2RustUnnamed_19 = 18;
pub const MSGPACK_CS_INT_16: C2RustUnnamed_19 = 17;
pub const MSGPACK_CS_INT_8: C2RustUnnamed_19 = 16;
pub const MSGPACK_CS_UINT_64: C2RustUnnamed_19 = 15;
pub const MSGPACK_CS_UINT_32: C2RustUnnamed_19 = 14;
pub const MSGPACK_CS_UINT_16: C2RustUnnamed_19 = 13;
pub const MSGPACK_CS_UINT_8: C2RustUnnamed_19 = 12;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub i: uint64_t,
    pub f: ::core::ffi::c_double,
}
pub const MSGPACK_CS_DOUBLE: C2RustUnnamed_19 = 11;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub i: uint32_t,
    pub f: ::core::ffi::c_float,
}
pub const MSGPACK_CS_FLOAT: C2RustUnnamed_19 = 10;
pub const MSGPACK_SERIALIZE_TYPE_NONE: msgpack_serialize_type = 0;
pub type msgpack_serialize_data_t = *mut HashTable;
pub type msgpack_serialize_type = ::core::ffi::c_uint;
pub const MSGPACK_SERIALIZE_TYPE_ENUM: msgpack_serialize_type = 6;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT_REFERENCE: msgpack_serialize_type = 5;
pub const MSGPACK_SERIALIZE_TYPE_OBJECT: msgpack_serialize_type = 4;
pub const MSGPACK_SERIALIZE_TYPE_CUSTOM_OBJECT: msgpack_serialize_type = 3;
pub const MSGPACK_SERIALIZE_TYPE_RECURSIVE: msgpack_serialize_type = 2;
pub const MSGPACK_SERIALIZE_TYPE_REFERENCE: msgpack_serialize_type = 1;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub type C2RustUnnamed_21 = ::core::ffi::c_int;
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
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const APC_SERIALIZER_ABI: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"0\0")
};
unsafe extern "C" fn apc_register_serializer(
    mut name: *const ::core::ffi::c_char,
    mut serialize: apc_serialize_t,
    mut unserialize: apc_unserialize_t,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut php_lookup: *mut zend_string = zend_string_init(
        b"\0apc_register_serializer-0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut magic: *mut zval = zend_get_constant(php_lookup);
    if !magic.is_null() {
        let mut register_func: apc_register_serializer_t = ::core::mem::transmute::<
            ::libc::intptr_t,
            apc_register_serializer_t,
        >((*magic).value.lval as ::libc::intptr_t);
        if register_func.is_some() {
            retval = register_func
                .expect("non-null function pointer")(name, serialize, unserialize, NULL);
        }
    }
    zend_string_release(php_lookup as *mut zend_string);
    return retval;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[no_mangle]
pub static mut msgpack_globals: zend_msgpack_globals = _zend_msgpack_globals {
    error_display: false,
    php_only: false,
    assoc: false,
    illegal_key_insert: false,
    use_str8_serialization: false,
    force_f32: false,
    serialize: C2RustUnnamed_16 {
        var_hash: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        level: 0,
    },
};
static mut arginfo_msgpack_serialize: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_msgpack_unserialize: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
pub static mut ini_entries: [zend_ini_entry_def; 7] = [_zend_ini_entry_def {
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
}; 7];
pub static mut msgpack_functions: [zend_function_entry; 5] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
pub unsafe extern "C" fn msgpack_init_globals(
    mut msgpack_globals_0: *mut zend_msgpack_globals,
) {
    if core_globals.display_errors != 0 {
        (*msgpack_globals_0).error_display = 1 as ::core::ffi::c_int != 0;
    } else {
        (*msgpack_globals_0).error_display = 0 as ::core::ffi::c_int != 0;
    }
    (*msgpack_globals_0).php_only = 1 as ::core::ffi::c_int != 0;
    (*msgpack_globals_0).assoc = 1 as ::core::ffi::c_int != 0;
    (*msgpack_globals_0).illegal_key_insert = 0 as ::core::ffi::c_int != 0;
    (*msgpack_globals_0).use_str8_serialization = 1 as ::core::ffi::c_int != 0;
    (*msgpack_globals_0).serialize.var_hash = NULL;
    (*msgpack_globals_0).serialize.level = 0 as ::core::ffi::c_uint;
}
pub unsafe extern "C" fn zm_startup_msgpack(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 622: globals + ini table registered Once in harness
    // INI_INIT (stripped here, apcu pattern); session/apcu
    // serializer registries are append-only, so guard the
    // registration against this per-request MINIT re-run.
    static SERIALIZERS_REGISTERED: ::std::sync::atomic::AtomicBool =
        ::std::sync::atomic::AtomicBool::new(false);
    if !SERIALIZERS_REGISTERED.swap(true, ::std::sync::atomic::Ordering::SeqCst) {
    php_session_register_serializer(
        b"msgpack\0" as *const u8 as *const ::core::ffi::c_char,
        Some(ps_srlzr_encode_msgpack as unsafe extern "C" fn() -> *mut zend_string),
        Some(
            ps_srlzr_decode_msgpack
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        ),
    );
    apc_register_serializer(
        b"msgpack\0" as *const u8 as *const ::core::ffi::c_char,
        Some(
            msgpack_apc_serializer
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *const zval,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            msgpack_apc_unserializer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut ::core::ffi::c_uchar,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        NULL,
    );
    }
    msgpack_init_class();
    zend_register_long_constant(
        b"MESSAGEPACK_OPT_PHPONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(1001 as ::core::ffi::c_int) as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MESSAGEPACK_OPT_ASSOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(1002 as ::core::ffi::c_int) as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MESSAGEPACK_OPT_FORCE_F32\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(1003 as ::core::ffi::c_int) as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    return SUCCESS;
}
unsafe extern "C" fn zm_shutdown_msgpack(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
unsafe extern "C" fn zm_info_msgpack(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"MessagePack Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Session Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"MessagePack APCu Serializer ABI\0" as *const u8 as *const ::core::ffi::c_char,
        APC_SERIALIZER_ABI.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"extension Version\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_MSGPACK_VERSION.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"header Version\0" as *const u8 as *const ::core::ffi::c_char,
        b"3.2.0\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub static mut msgpack_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"msgpack\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const msgpack_functions as *mut zend_function_entry,
        module_startup_func: Some(
            zm_startup_msgpack
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_msgpack
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_msgpack as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_MSGPACK_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_encode_msgpack() -> *mut zend_string {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut var_hash: msgpack_serialize_data_t = ::core::ptr::null_mut::<HashTable>();
    msgpack_serialize_var_init(&raw mut var_hash);
    msgpack_serialize_zval(
        &raw mut buf,
        &raw mut ps_globals.http_session_vars,
        var_hash as *mut HashTable,
    );
    msgpack_serialize_var_destroy(&raw mut var_hash);
    smart_str_0(&raw mut buf);
    return buf.s;
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_decode_msgpack(
    mut val: *const ::core::ffi::c_char,
    mut vallen: size_t,
) -> zend_result {
    let mut ret: ::core::ffi::c_int = 0;
    let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mp: msgpack_unpack_t = msgpack_unpack_context {
        user: msgpack_unpack_data {
            retval: ::core::ptr::null_mut::<zval>(),
            eof: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            count: 0,
            deps: 0,
            stack: [0; 1024],
            var_hash: msgpack_var_hash {
                first: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                last: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                first_dtor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                last_dtor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                allowed_classes: ::core::ptr::null_mut::<HashTable>(),
            },
        },
        cs: 0,
        trail: 0,
        top: 0,
        stack: [msgpack_unpack_stack {
            obj: ::core::ptr::null_mut::<zval>(),
            count: 0,
            ct: 0,
            map_key: ::core::ptr::null_mut::<zval>(),
        }; 1024],
    };
    let mut off: size_t = 0 as size_t;
    msgpack_unserialize_init(&raw mut mp);
    tmp.u1.type_info = IS_UNDEF as uint32_t;
    mp.user.retval = &raw mut tmp;
    mp.user.eof = val.offset(vallen as isize);
    ret = msgpack_unserialize_execute(&raw mut mp, val, vallen, &raw mut off);
    if zval_get_type(mp.user.retval) as ::core::ffi::c_int == IS_REFERENCE {
        if (zval_get_type(mp.user.retval) as ::core::ffi::c_int
            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            mp.user.retval = &raw mut (*(*mp.user.retval).value.ref_0).val as *mut zval;
        }
    }
    if ret == MSGPACK_UNPACK_EXTRA_BYTES as ::core::ffi::c_int
        || ret == MSGPACK_UNPACK_SUCCESS as ::core::ffi::c_int
    {
        msgpack_unserialize_var_destroy(
            &raw mut mp.user.var_hash,
            0 as ::core::ffi::c_int != 0,
        );
        match zval_get_type(mp.user.retval) as ::core::ffi::c_int {
            IS_ARRAY | IS_OBJECT => {
                let mut __ht: *const HashTable = if zval_get_type(mp.user.retval)
                    as ::core::ffi::c_int == 7 as ::core::ffi::c_int
                {
                    (*mp.user.retval).value.arr as *mut _zend_array
                } else if zval_get_type(mp.user.retval) as ::core::ffi::c_int
                    == 8 as ::core::ffi::c_int
                {
                    (*(*(*mp.user.retval).value.obj).handlers)
                        .get_properties
                        .expect(
                            "non-null function pointer",
                        )((*mp.user.retval).value.obj as *mut zend_object)
                        as *mut _zend_array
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
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z = (*_z).value.zv as *mut zval;
                        }
                    }
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        key_str = __key;
                        value = _z;
                        if !key_str.is_null() {
                            php_set_session_var(
                                key_str,
                                value,
                                ::core::ptr::null_mut::<php_unserialize_data_t>(),
                            );
                            php_add_session_var(key_str);
                            (*value).u1.type_info = IS_UNDEF as uint32_t;
                        }
                    }
                    _count = _count.wrapping_sub(1);
                }
            }
            _ => {}
        }
        zval_ptr_dtor(&raw mut tmp);
    } else {
        msgpack_unserialize_var_destroy(
            &raw mut mp.user.var_hash,
            1 as ::core::ffi::c_int != 0,
        );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_msgpack_serialize(
    mut buf: *mut smart_str,
    mut val: *mut zval,
) {
    let mut var_hash: msgpack_serialize_data_t = ::core::ptr::null_mut::<HashTable>();
    msgpack_serialize_var_init(&raw mut var_hash);
    msgpack_serialize_zval(buf, val, var_hash as *mut HashTable);
    msgpack_serialize_var_destroy(&raw mut var_hash);
}
#[no_mangle]
pub unsafe extern "C" fn php_msgpack_unserialize(
    mut return_value: *mut zval,
    mut str: *mut ::core::ffi::c_char,
    mut str_len: size_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut off: size_t = 0 as size_t;
    let mut mp: msgpack_unpack_t = msgpack_unpack_context {
        user: msgpack_unpack_data {
            retval: ::core::ptr::null_mut::<zval>(),
            eof: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: 0,
            count: 0,
            deps: 0,
            stack: [0; 1024],
            var_hash: msgpack_var_hash {
                first: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                last: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                first_dtor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                last_dtor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                allowed_classes: ::core::ptr::null_mut::<HashTable>(),
            },
        },
        cs: 0,
        trail: 0,
        top: 0,
        stack: [msgpack_unpack_stack {
            obj: ::core::ptr::null_mut::<zval>(),
            count: 0,
            ct: 0,
            map_key: ::core::ptr::null_mut::<zval>(),
        }; 1024],
    };
    if str_len <= 0 as size_t {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    }
    msgpack_unserialize_init(&raw mut mp);
    mp.user.retval = return_value;
    mp.user.eof = str.offset(str_len as isize);
    ret = msgpack_unserialize_execute(&raw mut mp, str, str_len, &raw mut off);
    match ret {
        -2 => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (%s) Memory error\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"php_msgpack_unserialize\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        -1 => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (%s) Parse error\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"php_msgpack_unserialize\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        0 => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (%s) Insufficient data for unserializing\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"php_msgpack_unserialize\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        1 | 2 => {
            msgpack_unserialize_var_destroy(
                &raw mut mp.user.var_hash,
                0 as ::core::ffi::c_int != 0,
            );
            if off < str_len {
                if msgpack_globals.error_display {
                    zend_error(
                        E_WARNING,
                        b"[msgpack] (%s) Extra bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"php_msgpack_unserialize\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            if zval_get_type(return_value) as ::core::ffi::c_int == IS_REFERENCE {
                let mut _z: *mut zval = return_value;
                let mut ref_0: *mut zend_reference = ::core::ptr::null_mut::<
                    zend_reference,
                >();
                ref_0 = (*_z).value.ref_0;
                let mut _z1: *mut zval = _z;
                let mut _z2: *const zval = &raw mut (*ref_0).val;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if 0 != 0 {
                    if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                        _efree_8(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 16 as usize
                    {
                        _efree_16(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 24 as usize
                    {
                        _efree_24(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 32 as usize
                    {
                        _efree_32(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 40 as usize
                    {
                        _efree_40(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 48 as usize
                    {
                        _efree_48(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 56 as usize
                    {
                        _efree_56(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 64 as usize
                    {
                        _efree_64(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 80 as usize
                    {
                        _efree_80(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 96 as usize
                    {
                        _efree_96(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 112 as usize
                    {
                        _efree_112(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 128 as usize
                    {
                        _efree_128(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 160 as usize
                    {
                        _efree_160(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 192 as usize
                    {
                        _efree_192(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 224 as usize
                    {
                        _efree_224(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 256 as usize
                    {
                        _efree_256(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 320 as usize
                    {
                        _efree_320(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 384 as usize
                    {
                        _efree_384(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 448 as usize
                    {
                        _efree_448(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 512 as usize
                    {
                        _efree_512(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 640 as usize
                    {
                        _efree_640(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 768 as usize
                    {
                        _efree_768(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 896 as usize
                    {
                        _efree_896(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 1024 as usize
                    {
                        _efree_1024(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 1280 as usize
                    {
                        _efree_1280(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 1536 as usize
                    {
                        _efree_1536(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 1792 as usize
                    {
                        _efree_1792(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 2048 as usize
                    {
                        _efree_2048(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 2560 as usize
                    {
                        _efree_2560(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= 3072 as usize
                    {
                        _efree_3072(ref_0 as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<zend_reference>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _efree_large(
                            ref_0 as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_reference>() as size_t,
                        );
                    } else {
                        _efree_huge(
                            ref_0 as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_reference>() as size_t,
                        );
                    }
                } else {
                    _efree(ref_0 as *mut ::core::ffi::c_void);
                }
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        _ => {
            if msgpack_globals.error_display {
                zend_error(
                    E_WARNING,
                    b"[msgpack] (%s) Unknown result\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"php_msgpack_unserialize\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    zval_ptr_dtor_nogc(return_value as *mut zval);
    msgpack_unserialize_var_destroy(
        &raw mut mp.user.var_hash,
        1 as ::core::ffi::c_int != 0,
    );
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn zif_msgpack_serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parameter: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut parameter,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    php_msgpack_serialize(&raw mut buf, parameter);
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
unsafe extern "C" fn zif_msgpack_unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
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
    };
}
unsafe extern "C" fn msgpack_apc_serializer(
    mut buf: *mut *mut ::core::ffi::c_uchar,
    mut buf_len: *mut size_t,
    mut value: *const zval,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut res: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    php_msgpack_serialize(&raw mut res, value as *mut zval);
    if !res.s.is_null() {
        smart_str_0(&raw mut res);
        *buf = _estrndup(&raw mut (*res.s).val as *mut ::core::ffi::c_char, (*res.s).len)
            as *mut ::core::ffi::c_uchar;
        *buf_len = (*res.s).len;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn msgpack_apc_unserializer(
    mut value: *mut zval,
    mut buf: *mut ::core::ffi::c_uchar,
    mut buf_len: size_t,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if buf_len > 0 as size_t
        && php_msgpack_unserialize(value, buf as *mut ::core::ffi::c_char, buf_len)
            == SUCCESS as ::core::ffi::c_int
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
pub const PHP_MSGPACK_VERSION: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"3.0.1\0")
};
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
        current_block = 17243306301642579600;
    } else {
        current_block = 11006700562992250127;
    }
    '__out: loop {
        match current_block {
            17243306301642579600 => {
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
                            current_block = 4471560071752560389;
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
                            current_block = 4471560071752560389;
                        } else if 0xc0 as ::core::ffi::c_int <= *p as ::core::ffi::c_int
                            && *p as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int
                        {
                            match *p as ::core::ffi::c_int {
                                192 => {
                                    ret = msgpack_unserialize_nil(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 4471560071752560389;
                                }
                                194 => {
                                    ret = msgpack_unserialize_false(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 4471560071752560389;
                                }
                                195 => {
                                    ret = msgpack_unserialize_true(user, &raw mut obj);
                                    if ret < 0 as ::core::ffi::c_int {
                                        break;
                                    }
                                    current_block = 4471560071752560389;
                                }
                                196 | 197 | 198 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                }
                                199 | 200 | 201 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << ((*p as ::core::ffi::c_uint)
                                            .wrapping_add(1 as ::core::ffi::c_uint)
                                            & 0x3 as ::core::ffi::c_uint)) as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                }
                                202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210
                                | 211 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                }
                                212 | 213 | 214 | 215 => {
                                    trail = (((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint))
                                        + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                    } else {
                                        cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 1035606975077547986;
                                    }
                                }
                                216 => {
                                    trail = (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                    } else {
                                        cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 1035606975077547986;
                                    }
                                }
                                217 | 218 | 219 => {
                                    trail = ((1 as ::core::ffi::c_int)
                                        << (*p as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint))
                                        as ::core::ffi::c_uint;
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                }
                                220 | 221 | 222 | 223 => {
                                    trail = (2 as ::core::ffi::c_uint)
                                        << (*p as ::core::ffi::c_uint & 0x1 as ::core::ffi::c_uint);
                                    cs = *p as ::core::ffi::c_uint
                                        & 0x1f as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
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
                                current_block = 5852810442370435148;
                            } else {
                                cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                    as ::core::ffi::c_uint;
                                current_block = 1035606975077547986;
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
                                    current_block = 4471560071752560389;
                                } else {
                                    (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                        as ::core::ffi::c_int as ::core::ffi::c_uint;
                                    (*stack.offset(top as isize)).count = (*p
                                        as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                                        as size_t;
                                    top = top.wrapping_add(1);
                                    current_block = 1825434100048552410;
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
                                    current_block = 4471560071752560389;
                                } else {
                                    (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                        as ::core::ffi::c_int as ::core::ffi::c_uint;
                                    (*stack.offset(top as isize)).count = (*p
                                        as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                                        as size_t;
                                    top = top.wrapping_add(1);
                                    current_block = 1825434100048552410;
                                }
                            }
                        } else {
                            ret = MSGPACK_UNPACK_PARSE_ERROR as ::core::ffi::c_int;
                            break;
                        }
                    }
                    _ => {
                        current_block = 670648647457360606;
                    }
                }
                loop {
                    match current_block {
                        1035606975077547986 => {
                            p = p.offset(1);
                            current_block = 670648647457360606;
                        }
                        1825434100048552410 => {
                            cs = MSGPACK_CS_HEADER as ::core::ffi::c_int
                                as ::core::ffi::c_uint;
                            p = p.offset(1);
                            if p != pe {
                                current_block = 11006700562992250127;
                                break;
                            } else {
                                current_block = 17243306301642579600;
                                break;
                            }
                        }
                        670648647457360606 => {
                            if (pe.offset_from(p) as ::core::ffi::c_long as size_t)
                                < trail as size_t
                            {
                                current_block = 17243306301642579600;
                                break;
                            }
                            n = p as *const ::core::ffi::c_void;
                            p = p
                                .offset(
                                    trail.wrapping_sub(1 as ::core::ffi::c_uint) as isize,
                                );
                            match cs {
                                10 => {
                                    let mut mem: C2RustUnnamed_18 = C2RustUnnamed_18 { i: 0 };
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
                                        current_block = 4471560071752560389;
                                        continue;
                                    }
                                }
                                11 => {
                                    let mut mem_0: C2RustUnnamed_17 = C2RustUnnamed_17 { i: 0 };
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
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
                                        current_block = 4471560071752560389;
                                        continue;
                                    }
                                }
                                20 => {
                                    trail = (1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                21 => {
                                    trail = (2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                22 => {
                                    trail = (4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                23 => {
                                    trail = (8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                24 => {
                                    trail = (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                25 => {
                                    trail = *(n as *mut uint8_t) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 5852810442370435148;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                4 => {
                                    trail = *(n as *mut uint8_t) as ::core::ffi::c_uint;
                                    if !(trail == 0 as ::core::ffi::c_uint) {
                                        cs = MSGPACK_ACS_BIN_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 1035606975077547986;
                                        continue;
                                    }
                                }
                                7 => {
                                    trail = (*(n as *mut uint8_t) as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                                    if trail == 0 as ::core::ffi::c_uint {
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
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
                                        current_block = 5852810442370435148;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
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
                                        current_block = 1035606975077547986;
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
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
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
                                        current_block = 5852810442370435148;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_STR_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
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
                                        current_block = 1035606975077547986;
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
                                        current_block = 1521266588389229371;
                                        continue;
                                    }
                                    cs = MSGPACK_ACS_EXT_VALUE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint;
                                    current_block = 1035606975077547986;
                                    continue;
                                }
                                32 => {
                                    current_block = 5852810442370435148;
                                    continue;
                                }
                                33 => {}
                                34 => {
                                    current_block = 1521266588389229371;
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
                                            current_block = 4471560071752560389;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_11 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 1825434100048552410;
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
                                            current_block = 4471560071752560389;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_ARRAY_ITEM
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_12 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 1825434100048552410;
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
                                            current_block = 4471560071752560389;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_13 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 1825434100048552410;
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
                                            current_block = 4471560071752560389;
                                            continue;
                                        } else {
                                            (*stack.offset(top as isize)).ct = MSGPACK_CT_MAP_KEY
                                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                                            (*stack.offset(top as isize)).count = tmp_14 as size_t;
                                            top = top.wrapping_add(1);
                                            current_block = 1825434100048552410;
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
                                current_block = 4471560071752560389;
                            }
                        }
                        1521266588389229371 => {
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
                                current_block = 4471560071752560389;
                            }
                        }
                        5852810442370435148 => {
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
                                current_block = 4471560071752560389;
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
                                            current_block = 1825434100048552410;
                                            continue;
                                        }
                                        obj = (*c).obj;
                                        top = top.wrapping_sub(1);
                                        current_block = 4471560071752560389;
                                    }
                                    1 => {
                                        (*c).map_key = obj;
                                        (*c).ct = MSGPACK_CT_MAP_VALUE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint;
                                        current_block = 1825434100048552410;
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
                                            current_block = 4471560071752560389;
                                        } else {
                                            (*c).ct = MSGPACK_CT_MAP_KEY as ::core::ffi::c_int
                                                as ::core::ffi::c_uint;
                                            current_block = 1825434100048552410;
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
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"msgpack.error_display\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"msgpack.php_only\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 1 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"msgpack.assoc\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 2 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"msgpack.illegal_key_insert\0" as *const u8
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
            mh_arg1: 3 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"msgpack.use_str8_serialization\0" as *const u8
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
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"msgpack.force_f32\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 5 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut msgpack_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL,
            mh_arg2: NULL,
            mh_arg3: NULL,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    msgpack_functions = [
        _zend_function_entry {
            fname: b"msgpack_serialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_msgpack_serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"msgpack_unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_msgpack_unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"msgpack_pack\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_msgpack_serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"msgpack_unpack\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_msgpack_unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_msgpack_unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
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
    arginfo_msgpack_unserialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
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
                ptr: NULL,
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
                ptr: NULL,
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
    arginfo_msgpack_serialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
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
                ptr: NULL,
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
