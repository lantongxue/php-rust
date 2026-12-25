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
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_string(arg: *mut zval, str: *const ::core::ffi::c_char) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn gethostname(__name: *mut ::core::ffi::c_char, __len: size_t) -> ::core::ffi::c_int;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn getnameinfo(
        __sa: *const sockaddr,
        __salen: socklen_t,
        __host: *mut ::core::ffi::c_char,
        __hostlen: socklen_t,
        __serv: *mut ::core::ffi::c_char,
        __servlen: socklen_t,
        __flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn dn_skipname(
        _: *const ::core::ffi::c_uchar,
        _: *const ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn dn_expand(
        _: *const ::core::ffi::c_uchar,
        _: *const ::core::ffi::c_uchar,
        _: *const ::core::ffi::c_uchar,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __res_ninit(_: res_state) -> ::core::ffi::c_int;
    fn res_nsearch(
        _: res_state,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_uchar,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __res_nclose(_: res_state);
    fn php_network_gethostbyname(name: *const ::core::ffi::c_char) -> *mut hostent;
}
pub type size_t = usize;
pub type __u_short = ::core::ffi::c_ushort;
pub type __u_long = ::core::ffi::c_ulong;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __socklen_t = ::core::ffi::c_uint;
pub type u_short = __u_short;
pub type u_long = __u_long;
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
pub type socklen_t = __socklen_t;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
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
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type __ns_class = ::core::ffi::c_uint;
pub const ns_c_max: __ns_class = 65536;
pub const ns_c_any: __ns_class = 255;
pub const ns_c_none: __ns_class = 254;
pub const ns_c_hs: __ns_class = 4;
pub const ns_c_chaos: __ns_class = 3;
pub const ns_c_2: __ns_class = 2;
pub const ns_c_in: __ns_class = 1;
pub const ns_c_invalid: __ns_class = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct HEADER {
    pub id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount: [u8; 12],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __res_state {
    pub retrans: ::core::ffi::c_int,
    pub retry: ::core::ffi::c_int,
    pub options: ::core::ffi::c_ulong,
    pub nscount: ::core::ffi::c_int,
    pub nsaddr_list: [sockaddr_in; 3],
    pub id: ::core::ffi::c_ushort,
    pub dnsrch: [*mut ::core::ffi::c_char; 7],
    pub defdname: [::core::ffi::c_char; 256],
    pub pfcode: ::core::ffi::c_ulong,
    pub ndots_nsort_ipv6_unavail_unused: [u8; 4],
    pub sort_list: [C2RustUnnamed_18; 10],
    pub __glibc_unused_qhook: *mut ::core::ffi::c_void,
    pub __glibc_unused_rhook: *mut ::core::ffi::c_void,
    pub res_h_errno: ::core::ffi::c_int,
    pub _vcsock: ::core::ffi::c_int,
    pub _flags: ::core::ffi::c_uint,
    pub _u: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub pad: [::core::ffi::c_char; 52],
    pub _ext: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub nscount: uint16_t,
    pub nsmap: [uint16_t; 3],
    pub nssocks: [::core::ffi::c_int; 3],
    pub nscount6: uint16_t,
    pub nsinit: uint16_t,
    pub nsaddrs: [*mut sockaddr_in6; 3],
    pub __glibc_reserved: [::core::ffi::c_uint; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub addr: in_addr,
    pub mask: uint32_t,
}

// Hand-written bitfield accessors (round 12): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). The 12-byte
// storage is read/written as a little-endian u128 (zero-padded);
// bit offsets mirror arpa/nameser.h's HEADER bitfield order.
impl HEADER {
    fn bits(&self) -> u128 {
        let mut b = [0u8; 16];
        b[..12].copy_from_slice(&self.id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount);
        u128::from_le_bytes(b)
    }
    fn set_bits(&mut self, bits: u128) {
        let b = bits.to_le_bytes();
        self.id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount.copy_from_slice(&b[..12]);
    }
    pub fn set_id(&mut self, value: u32) {
        let bits = (self.bits() & !(65535u128 << 0)) | (((value as u128) & 65535) << 0);
        self.set_bits(bits);
    }
    pub fn set_rd(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 16)) | (((value as u128) & 1) << 16);
        self.set_bits(bits);
    }
    pub fn set_tc(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 17)) | (((value as u128) & 1) << 17);
        self.set_bits(bits);
    }
    pub fn set_aa(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 18)) | (((value as u128) & 1) << 18);
        self.set_bits(bits);
    }
    pub fn set_opcode(&mut self, value: u32) {
        let bits = (self.bits() & !(15u128 << 19)) | (((value as u128) & 15) << 19);
        self.set_bits(bits);
    }
    pub fn set_qr(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 23)) | (((value as u128) & 1) << 23);
        self.set_bits(bits);
    }
    pub fn set_rcode(&mut self, value: u32) {
        let bits = (self.bits() & !(15u128 << 24)) | (((value as u128) & 15) << 24);
        self.set_bits(bits);
    }
    pub fn set_cd(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 28)) | (((value as u128) & 1) << 28);
        self.set_bits(bits);
    }
    pub fn set_ad(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 29)) | (((value as u128) & 1) << 29);
        self.set_bits(bits);
    }
    pub fn set_unused(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 30)) | (((value as u128) & 1) << 30);
        self.set_bits(bits);
    }
    pub fn set_ra(&mut self, value: u32) {
        let bits = (self.bits() & !(1u128 << 31)) | (((value as u128) & 1) << 31);
        self.set_bits(bits);
    }
    pub fn set_qdcount(&mut self, value: u32) {
        let bits = (self.bits() & !(65535u128 << 32)) | (((value as u128) & 65535) << 32);
        self.set_bits(bits);
    }
    pub fn set_ancount(&mut self, value: u32) {
        let bits = (self.bits() & !(65535u128 << 48)) | (((value as u128) & 65535) << 48);
        self.set_bits(bits);
    }
    pub fn set_nscount(&mut self, value: u32) {
        let bits = (self.bits() & !(65535u128 << 64)) | (((value as u128) & 65535) << 64);
        self.set_bits(bits);
    }
    pub fn set_arcount(&mut self, value: u32) {
        let bits = (self.bits() & !(65535u128 << 80)) | (((value as u128) & 65535) << 80);
        self.set_bits(bits);
    }
    pub fn qdcount(&self) -> u32 {
        ((self.bits() >> 32) & 65535u128) as u32
    }
    pub fn ancount(&self) -> u32 {
        ((self.bits() >> 48) & 65535u128) as u32
    }
    pub fn nscount(&self) -> u32 {
        ((self.bits() >> 64) & 65535u128) as u32
    }
    pub fn arcount(&self) -> u32 {
        ((self.bits() >> 80) & 65535u128) as u32
    }
}
pub type res_state = *mut __res_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub union querybuf {
    pub qb1: HEADER,
    pub qb2: [uint8_t; 65536],
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const INET_ADDRSTRLEN: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const HOST_NOT_FOUND: ::core::ffi::c_int = 1;
pub const TRY_AGAIN: ::core::ffi::c_int = 2;
pub const NO_RECOVERY: ::core::ffi::c_int = 3;
pub const NO_DATA: ::core::ffi::c_int = 4;
pub const NI_NAMEREQD: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NS_HFIXEDSZ: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const NS_QFIXEDSZ: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NS_INT32SZ: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NS_INT16SZ: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const HFIXEDSZ: ::core::ffi::c_int = NS_HFIXEDSZ;
pub const QFIXEDSZ: ::core::ffi::c_int = NS_QFIXEDSZ;
pub const INT32SZ: ::core::ffi::c_int = NS_INT32SZ;
pub const INT16SZ: ::core::ffi::c_int = NS_INT16SZ;
pub const MAXNS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const DNS_T_A: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DNS_T_NS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DNS_T_CNAME: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DNS_T_SOA: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const DNS_T_PTR: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const DNS_T_HINFO: ::core::ffi::c_int = 13;
pub const DNS_T_MX: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const DNS_T_TXT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const DNS_T_AAAA: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const DNS_T_SRV: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const DNS_T_NAPTR: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const DNS_T_A6: ::core::ffi::c_int = 38 as ::core::ffi::c_int;
pub const DNS_T_CAA: ::core::ffi::c_int = 257 as ::core::ffi::c_int;
pub const DNS_T_ANY: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zif_gethostname(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buf: [::core::ffi::c_char; 65] = [0; 65];
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    if gethostname(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 65]>() as size_t,
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to fetch host [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
            *__errno_location(),
            strerror(*__errno_location()),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gethostbyaddr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut addr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut addr_len: size_t = 0;
    let mut hostname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut addr,
                    &raw mut addr_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    hostname = php_gethostbyaddr(addr);
    if php_zend_type_core::ptr_is_absent(hostname.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Address is not a valid IPv4 or IPv6 address\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = hostname;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
unsafe extern "C" fn php_gethostbyaddr(mut ip: *mut ::core::ffi::c_char) -> *mut zend_string {
    let mut sa4: sockaddr_in = sockaddr_in {
        sin_family: 0,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let mut sa6: sockaddr_in6 = sockaddr_in6 {
        sin6_family: 0,
        sin6_port: 0,
        sin6_flowinfo: 0,
        sin6_addr: in6_addr {
            __in6_u: C2RustUnnamed_15 {
                __u6_addr8: [0; 16],
            },
        },
        sin6_scope_id: 0,
    };
    let mut out: [::core::ffi::c_char; 1025] = [0; 1025];
    memset(
        &raw mut sa4 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_in>() as size_t,
    );
    memset(
        &raw mut sa6 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_in6>() as size_t,
    );
    if inet_pton(
        AF_INET6,
        ip,
        &raw mut sa6.sin6_addr as *mut ::core::ffi::c_void,
    ) != 0
    {
        sa6.sin6_family = AF_INET6 as sa_family_t;
        if getnameinfo(
            &raw mut sa6 as *mut sockaddr,
            ::core::mem::size_of::<sockaddr_in6>() as socklen_t,
            &raw mut out as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1025]>() as socklen_t,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as socklen_t,
            NI_NAMEREQD,
        ) != 0 as ::core::ffi::c_int
        {
            return zend_string_init(ip, strlen(ip), 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        }
        return zend_string_init(
            &raw mut out as *mut ::core::ffi::c_char,
            strlen(&raw mut out as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if inet_pton(
        AF_INET,
        ip,
        &raw mut sa4.sin_addr as *mut ::core::ffi::c_void,
    ) != 0
    {
        sa4.sin_family = AF_INET as sa_family_t;
        if getnameinfo(
            &raw mut sa4 as *mut sockaddr,
            ::core::mem::size_of::<sockaddr_in>() as socklen_t,
            &raw mut out as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1025]>() as socklen_t,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as socklen_t,
            NI_NAMEREQD,
        ) != 0 as ::core::ffi::c_int
        {
            return zend_string_init(ip, strlen(ip), 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        }
        return zend_string_init(
            &raw mut out as *mut ::core::ffi::c_char,
            strlen(&raw mut out as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn zif_gethostbyname(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut ipaddr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut hostname,
                    &raw mut hostname_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if hostname_len > MAXFQDNLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Host name cannot be longer than %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXFQDNLEN,
        );
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(hostname, hostname_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    ipaddr = php_gethostbyname(hostname);
    if php_zend_type_core::ptr_is_absent(ipaddr.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Host name to ip failed %s\0" as *const u8 as *const ::core::ffi::c_char,
            hostname,
        );
        let mut __z_1: *mut zval = return_value;
        let mut __s_0: *mut zend_string =
            zend_string_init(hostname, hostname_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        let mut __z_2: *mut zval = return_value;
        let mut __s_1: *mut zend_string = ipaddr;
        (*__z_2).value.str_0 = __s_1 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gethostbynamel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut hp: *mut hostent = ::core::ptr::null_mut::<hostent>();
    let mut in_0: in_addr = in_addr { s_addr: 0 };
    let mut i: ::core::ffi::c_int = 0;
    let mut addr4: [::core::ffi::c_char; 16] = [0; 16];
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 10399321362245223758;
            } else {
                current_block_41 = 15089075282327824602;
            }
        } else {
            current_block_41 = 15089075282327824602;
        }
        match current_block_41 {
            10399321362245223758 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut hostname,
                    &raw mut hostname_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if hostname_len > MAXFQDNLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Host name cannot be longer than %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXFQDNLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    hp = php_network_gethostbyname(hostname);
    if php_zend_type_core::ptr_is_absent(hp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_int;
    loop {
        let mut ipaddr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut h_addr_entry: *mut in_addr = ::core::ptr::null_mut::<in_addr>();
        memcpy(
            &raw mut h_addr_entry as *mut ::core::ffi::c_void,
            (*hp).h_addr_list.offset(i as isize) as *mut *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<*mut in_addr>() as size_t,
        );
        if php_zend_type_core::ptr_is_absent(h_addr_entry.is_null()) {
            return;
        }
        in_0 = *h_addr_entry;
        ipaddr = inet_ntop(
            AF_INET,
            &raw mut in_0 as *const ::core::ffi::c_void,
            &raw mut addr4 as *mut ::core::ffi::c_char,
            INET_ADDRSTRLEN as socklen_t,
        );
        if php_zend_type_core::ptr_is_absent(ipaddr.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Host name to ip failed %s\0" as *const u8 as *const ::core::ffi::c_char,
                hostname,
            );
        } else {
            add_next_index_string(return_value, ipaddr);
        }
        i += 1;
    }
}
unsafe extern "C" fn php_gethostbyname(mut name: *mut ::core::ffi::c_char) -> *mut zend_string {
    let mut hp: *mut hostent = ::core::ptr::null_mut::<hostent>();
    let mut h_addr_0: *mut in_addr = ::core::ptr::null_mut::<in_addr>();
    let mut in_0: in_addr = in_addr { s_addr: 0 };
    let mut addr4: [::core::ffi::c_char; 16] = [0; 16];
    let mut address: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    hp = php_network_gethostbyname(name);
    if php_zend_type_core::ptr_is_absent(hp.is_null()) {
        return zend_string_init(name, strlen(name), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    }
    memcpy(
        &raw mut h_addr_0 as *mut ::core::ffi::c_void,
        (*hp).h_addr_list.offset(0 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<*mut in_addr>() as size_t,
    );
    if php_zend_type_core::ptr_is_absent(h_addr_0.is_null()) {
        return zend_string_init(name, strlen(name), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    }
    memcpy(
        &raw mut in_0.s_addr as *mut ::core::ffi::c_void,
        h_addr_0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<in_addr_t>() as size_t,
    );
    address = inet_ntop(
        AF_INET,
        &raw mut in_0 as *const ::core::ffi::c_void,
        &raw mut addr4 as *mut ::core::ffi::c_char,
        INET_ADDRSTRLEN as socklen_t,
    );
    if php_zend_type_core::ptr_is_absent(address.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    return zend_string_init(address, strlen(address), 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
}
unsafe extern "C" fn _php_dns_free_res(mut res: *mut __res_state) {
    let mut ns: ::core::ffi::c_int = 0;
    ns = 0 as ::core::ffi::c_int;
    while ns < MAXNS {
        if !(*res)._u._ext.nsaddrs[ns as usize].is_null() {
            free((*res)._u._ext.nsaddrs[ns as usize] as *mut ::core::ffi::c_void);
            (*res)._u._ext.nsaddrs[ns as usize] = ::core::ptr::null_mut::<sockaddr_in6>();
        }
        ns += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dns_check_record(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut hp: *mut HEADER = ::core::ptr::null_mut::<HEADER>();
    let mut answer: querybuf = querybuf {
        qb1: {
            let mut init = HEADER {
                id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount: [0;
                    12],
            };
            init.set_id(0 as ::core::ffi::c_uint);
            init.set_rd(0);
            init.set_tc(0);
            init.set_aa(0);
            init.set_opcode(0);
            init.set_qr(0);
            init.set_rcode(0);
            init.set_cd(0);
            init.set_ad(0);
            init.set_unused(0);
            init.set_ra(0);
            init.set_qdcount(0);
            init.set_ancount(0);
            init.set_nscount(0);
            init.set_arcount(0);
            init
        },
    };
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut rectype: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut type_0: ::core::ffi::c_int = DNS_T_MX;
    let mut i: ::core::ffi::c_int = 0;
    let mut state: __res_state = __res_state {
        retrans: 0,
        retry: 0,
        options: 0,
        nscount: 0,
        nsaddr_list: [sockaddr_in {
            sin_family: 0,
            sin_port: 0,
            sin_addr: in_addr { s_addr: 0 },
            sin_zero: [0; 8],
        }; 3],
        id: 0,
        dnsrch: [::core::ptr::null_mut::<::core::ffi::c_char>(); 7],
        defdname: [0; 256],
        pfcode: 0,
        ndots_nsort_ipv6_unavail_unused: [0; 4],
        sort_list: [C2RustUnnamed_18 {
            addr: in_addr { s_addr: 0 },
            mask: 0,
        }; 10],
        __glibc_unused_qhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        __glibc_unused_rhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        res_h_errno: 0,
        _vcsock: 0,
        _flags: 0,
        _u: C2RustUnnamed_16 { pad: [0; 52] },
    };
    let mut handle: *mut __res_state = &raw mut state;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 5658374378798827547;
            } else {
                current_block_71 = 18317007320854588510;
            }
        } else {
            current_block_71 = 18317007320854588510;
        }
        match current_block_71 {
            5658374378798827547 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut hostname,
                    &raw mut hostname_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 5658374378798827547;
                        } else {
                            current_block_71 = 10095721787123848864;
                        }
                    } else {
                        current_block_71 = 10095721787123848864;
                    }
                    match current_block_71 {
                        5658374378798827547 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut rectype,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_zero(hostname_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::ptr_is_present(rectype.is_null()) {
        if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"A\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_A;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"NS\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_NS;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"MX\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_MX;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"PTR\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_PTR;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"ANY\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_ANY;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"SOA\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_SOA;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"CAA\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_CAA;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"TXT\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_TXT;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"CNAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_CNAME;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"AAAA\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_AAAA;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"SRV\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_SRV;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"NAPTR\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_NAPTR;
        } else if (*rectype).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*rectype).val as *mut ::core::ffi::c_char,
                (*rectype).len,
                b"A6\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            type_0 = DNS_T_A6;
        } else {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a valid DNS record type\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<__res_state>() as size_t,
    );
    if __res_ninit(handle as res_state) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    i = res_nsearch(
        handle as res_state,
        hostname,
        ns_c_in as ::core::ffi::c_int,
        type_0,
        &raw mut answer.qb2 as *mut ::core::ffi::c_uchar,
        ::core::mem::size_of::<querybuf>() as ::core::ffi::c_int,
    );
    __res_nclose(handle as res_state);
    _php_dns_free_res(handle);
    if i < 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    hp = &raw mut answer as *mut HEADER;
    (*return_value).u1.type_info = (if __bswap_16((*hp).ancount() as __uint16_t)
        as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn php_parserr(
    mut cp: *mut uint8_t,
    mut end: *mut uint8_t,
    mut answer: *mut querybuf,
    mut type_to_fetch: ::core::ffi::c_int,
    mut store: ::core::ffi::c_int,
    mut raw: bool,
    mut subarray: *mut zval,
) -> *mut uint8_t {
    let mut current_block: u64;
    let mut type_0: u_short = 0;
    let mut class: u_short = 0;
    let mut dlen: u_short = 0;
    let mut ttl: u_long = 0;
    let mut n: ::core::ffi::c_long = 0;
    let mut i: ::core::ffi::c_long = 0;
    let mut s: u_short = 0;
    let mut tp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut p: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut name: [::core::ffi::c_char; 1024] = [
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
    let mut have_v6_break: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut in_v6_break: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*subarray).u1.type_info = IS_UNDEF as uint32_t;
    n = dn_expand(
        &raw mut (*answer).qb2 as *mut uint8_t,
        end,
        cp,
        &raw mut name as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize).wrapping_sub(2 as usize)
            as ::core::ffi::c_int,
    ) as ::core::ffi::c_long;
    if n < 0 as ::core::ffi::c_long {
        return ::core::ptr::null_mut::<uint8_t>();
    }
    cp = cp.offset(n as isize);
    if !(cp.offset(10 as ::core::ffi::c_int as isize) > end) {
        let mut t_cp: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        type_0 = ((*t_cp.offset(0 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *t_cp.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
            as u_short;
        cp = cp.offset(NS_INT16SZ as isize);
        let mut t_cp_0: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        class = ((*t_cp_0.offset(0 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *t_cp_0.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
            as u_short;
        cp = cp.offset(NS_INT16SZ as isize);
        let mut t_cp_1: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        ttl = ((*t_cp_1.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
            << 24 as ::core::ffi::c_int
            | (*t_cp_1.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                << 16 as ::core::ffi::c_int
            | (*t_cp_1.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                << 8 as ::core::ffi::c_int
            | *t_cp_1.offset(3 as ::core::ffi::c_int as isize) as uint32_t) as u_long;
        cp = cp.offset(NS_INT32SZ as isize);
        let mut t_cp_2: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        dlen = ((*t_cp_2.offset(0 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *t_cp_2.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
            as u_short;
        cp = cp.offset(NS_INT16SZ as isize);
        if !(cp.offset(dlen as ::core::ffi::c_int as isize) > end) {
            if php_zend_type_core::value_is_zero(dlen as ::core::ffi::c_int) {
                return ::core::ptr::null_mut::<uint8_t>();
            }
            if type_to_fetch != DNS_T_ANY && type_0 as ::core::ffi::c_int != type_to_fetch {
                cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                return cp;
            }
            if php_zend_type_core::value_is_zero(store) {
                cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                return cp;
            }
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = subarray;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_string(
                subarray,
                b"host\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut name as *mut ::core::ffi::c_char,
            );
            add_assoc_string(
                subarray,
                b"class\0" as *const u8 as *const ::core::ffi::c_char,
                b"IN\0" as *const u8 as *const ::core::ffi::c_char,
            );
            add_assoc_long(
                subarray,
                b"ttl\0" as *const u8 as *const ::core::ffi::c_char,
                ttl as zend_long,
            );
            if raw {
                add_assoc_long(
                    subarray,
                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                    type_0 as zend_long,
                );
                add_assoc_stringl(
                    subarray,
                    b"data\0" as *const u8 as *const ::core::ffi::c_char,
                    cp as *mut ::core::ffi::c_char,
                    dlen as uint32_t as size_t,
                );
                cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                return cp;
            }
            match type_0 as ::core::ffi::c_int {
                DNS_T_A => {
                    if cp.offset(4 as ::core::ffi::c_int as isize) > end {
                        current_block = 3861118923295480020;
                    } else {
                        add_assoc_string(
                            subarray,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            b"A\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        ap_php_snprintf(
                            &raw mut name as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                            b"%d.%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                            *cp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                            *cp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                            *cp.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                            *cp.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                        );
                        add_assoc_string(
                            subarray,
                            b"ip\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut name as *mut ::core::ffi::c_char,
                        );
                        cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                        current_block = 6356445669134572965;
                    }
                }
                DNS_T_MX => {
                    if cp.offset(2 as ::core::ffi::c_int as isize) > end {
                        current_block = 3861118923295480020;
                    } else {
                        add_assoc_string(
                            subarray,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            b"MX\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        let mut t_cp_3: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_3.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_3.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"pri\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        current_block = 7569244062777902278;
                    }
                }
                DNS_T_CNAME => {
                    current_block = 7569244062777902278;
                }
                DNS_T_NS => {
                    current_block = 13531962572852360627;
                }
                DNS_T_PTR => {
                    current_block = 5195885391732876997;
                }
                DNS_T_HINFO => {
                    add_assoc_string(
                        subarray,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        b"HINFO\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                        current_block = 3861118923295480020;
                    } else {
                        n = (*cp as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(1);
                        if cp.offset(n as isize) > end {
                            current_block = 3861118923295480020;
                        } else {
                            add_assoc_stringl(
                                subarray,
                                b"cpu\0" as *const u8 as *const ::core::ffi::c_char,
                                cp as *mut ::core::ffi::c_char,
                                n as size_t,
                            );
                            cp = cp.offset(n as isize);
                            if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                                current_block = 3861118923295480020;
                            } else {
                                n = (*cp as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(1);
                                if cp.offset(n as isize) > end {
                                    current_block = 3861118923295480020;
                                } else {
                                    add_assoc_stringl(
                                        subarray,
                                        b"os\0" as *const u8 as *const ::core::ffi::c_char,
                                        cp as *mut ::core::ffi::c_char,
                                        n as size_t,
                                    );
                                    cp = cp.offset(n as isize);
                                    current_block = 6356445669134572965;
                                }
                            }
                        }
                    }
                }
                DNS_T_CAA => {
                    add_assoc_string(
                        subarray,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        b"CAA\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                        current_block = 3861118923295480020;
                    } else {
                        n = (*cp as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        add_assoc_long(
                            subarray,
                            b"flags\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        cp = cp.offset(1);
                        if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                            current_block = 3861118923295480020;
                        } else {
                            n = (*cp as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_long;
                            cp = cp.offset(1);
                            if cp.offset(n as isize) > end {
                                current_block = 3861118923295480020;
                            } else {
                                add_assoc_stringl(
                                    subarray,
                                    b"tag\0" as *const u8 as *const ::core::ffi::c_char,
                                    cp as *mut ::core::ffi::c_char,
                                    n as size_t,
                                );
                                cp = cp.offset(n as isize);
                                if (dlen as size_t) < (n as size_t).wrapping_add(2 as size_t) {
                                    current_block = 3861118923295480020;
                                } else {
                                    n = dlen as ::core::ffi::c_long - n - 2 as ::core::ffi::c_long;
                                    if cp.offset(n as isize) > end {
                                        current_block = 3861118923295480020;
                                    } else {
                                        add_assoc_stringl(
                                            subarray,
                                            b"value\0" as *const u8 as *const ::core::ffi::c_char,
                                            cp as *mut ::core::ffi::c_char,
                                            n as size_t,
                                        );
                                        cp = cp.offset(n as isize);
                                        current_block = 6356445669134572965;
                                    }
                                }
                            }
                        }
                    }
                }
                DNS_T_TXT => {
                    let mut l1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut l2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut entries: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut tp_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    add_assoc_string(
                        subarray,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        b"TXT\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    tp_0 = zend_string_alloc(dlen as size_t, 0 as ::core::ffi::c_int != 0)
                        as *mut zend_string;
                    let mut __arr_0: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_0: *mut zval = &raw mut entries;
                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    while l1 < dlen as ::core::ffi::c_int {
                        n = *cp.offset(l1 as isize) as ::core::ffi::c_long;
                        if l1 as ::core::ffi::c_long + n >= dlen as ::core::ffi::c_long {
                            n = (dlen as ::core::ffi::c_int - (l1 + 1 as ::core::ffi::c_int))
                                as ::core::ffi::c_long;
                        }
                        if php_zend_type_core::value_is_nonzero(n) {
                            memcpy(
                                (&raw mut (*tp_0).val as *mut ::core::ffi::c_char)
                                    .offset(l2 as isize)
                                    as *mut ::core::ffi::c_void,
                                cp.offset(l1 as isize)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *const ::core::ffi::c_void,
                                n as size_t,
                            );
                            add_next_index_stringl(
                                &raw mut entries,
                                (cp as *mut ::core::ffi::c_char)
                                    .offset(l1 as isize)
                                    .offset(1 as ::core::ffi::c_int as isize),
                                n as size_t,
                            );
                        }
                        l1 = (l1 as ::core::ffi::c_long + n + 1 as ::core::ffi::c_long)
                            as ::core::ffi::c_int;
                        l2 = (l2 as ::core::ffi::c_long + n) as ::core::ffi::c_int;
                    }
                    *(&raw mut (*tp_0).val as *mut ::core::ffi::c_char).offset(l2 as isize) =
                        '\0' as i32 as ::core::ffi::c_char;
                    (*tp_0).len = l2 as size_t;
                    cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                    add_assoc_str(
                        subarray,
                        b"txt\0" as *const u8 as *const ::core::ffi::c_char,
                        tp_0,
                    );
                    add_assoc_zval(
                        subarray,
                        b"entries\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut entries,
                    );
                    current_block = 6356445669134572965;
                }
                DNS_T_SOA => {
                    add_assoc_string(
                        subarray,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        b"SOA\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    n = dn_expand(
                        &raw mut (*answer).qb2 as *mut uint8_t,
                        end,
                        cp,
                        &raw mut name as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
                            .wrapping_sub(2 as usize) as ::core::ffi::c_int,
                    ) as ::core::ffi::c_long;
                    if n < 0 as ::core::ffi::c_long {
                        current_block = 3861118923295480020;
                    } else {
                        cp = cp.offset(n as isize);
                        add_assoc_string(
                            subarray,
                            b"mname\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut name as *mut ::core::ffi::c_char,
                        );
                        n = dn_expand(
                            &raw mut (*answer).qb2 as *mut uint8_t,
                            end,
                            cp,
                            &raw mut name as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
                                .wrapping_sub(2 as usize)
                                as ::core::ffi::c_int,
                        ) as ::core::ffi::c_long;
                        if n < 0 as ::core::ffi::c_long {
                            current_block = 3861118923295480020;
                        } else {
                            cp = cp.offset(n as isize);
                            add_assoc_string(
                                subarray,
                                b"rname\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut name as *mut ::core::ffi::c_char,
                            );
                            if cp.offset(
                                (5 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as isize,
                            ) > end
                            {
                                current_block = 3861118923295480020;
                            } else {
                                let mut t_cp_4: *const ::core::ffi::c_uchar =
                                    cp as *const ::core::ffi::c_uchar;
                                n = ((*t_cp_4.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int
                                    | (*t_cp_4.offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int
                                    | (*t_cp_4.offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int
                                    | *t_cp_4.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(NS_INT32SZ as isize);
                                add_assoc_long(
                                    subarray,
                                    b"serial\0" as *const u8 as *const ::core::ffi::c_char,
                                    n as zend_long,
                                );
                                let mut t_cp_5: *const ::core::ffi::c_uchar =
                                    cp as *const ::core::ffi::c_uchar;
                                n = ((*t_cp_5.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int
                                    | (*t_cp_5.offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int
                                    | (*t_cp_5.offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int
                                    | *t_cp_5.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(NS_INT32SZ as isize);
                                add_assoc_long(
                                    subarray,
                                    b"refresh\0" as *const u8 as *const ::core::ffi::c_char,
                                    n as zend_long,
                                );
                                let mut t_cp_6: *const ::core::ffi::c_uchar =
                                    cp as *const ::core::ffi::c_uchar;
                                n = ((*t_cp_6.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int
                                    | (*t_cp_6.offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int
                                    | (*t_cp_6.offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int
                                    | *t_cp_6.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(NS_INT32SZ as isize);
                                add_assoc_long(
                                    subarray,
                                    b"retry\0" as *const u8 as *const ::core::ffi::c_char,
                                    n as zend_long,
                                );
                                let mut t_cp_7: *const ::core::ffi::c_uchar =
                                    cp as *const ::core::ffi::c_uchar;
                                n = ((*t_cp_7.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int
                                    | (*t_cp_7.offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int
                                    | (*t_cp_7.offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int
                                    | *t_cp_7.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(NS_INT32SZ as isize);
                                add_assoc_long(
                                    subarray,
                                    b"expire\0" as *const u8 as *const ::core::ffi::c_char,
                                    n as zend_long,
                                );
                                let mut t_cp_8: *const ::core::ffi::c_uchar =
                                    cp as *const ::core::ffi::c_uchar;
                                n = ((*t_cp_8.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int
                                    | (*t_cp_8.offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int
                                    | (*t_cp_8.offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int
                                    | *t_cp_8.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                    as ::core::ffi::c_long;
                                cp = cp.offset(NS_INT32SZ as isize);
                                add_assoc_long(
                                    subarray,
                                    b"minimum-ttl\0" as *const u8 as *const ::core::ffi::c_char,
                                    n as zend_long,
                                );
                                current_block = 6356445669134572965;
                            }
                        }
                    }
                }
                DNS_T_AAAA => {
                    tp = &raw mut name as *mut ::core::ffi::c_char as *mut uint8_t;
                    if cp.offset((8 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize) > end
                    {
                        current_block = 3861118923295480020;
                    } else {
                        i = 0 as ::core::ffi::c_long;
                        while i < 8 as ::core::ffi::c_long {
                            let mut t_cp_9: *const ::core::ffi::c_uchar =
                                cp as *const ::core::ffi::c_uchar;
                            s = ((*t_cp_9.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int
                                | *t_cp_9.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                as u_short;
                            cp = cp.offset(NS_INT16SZ as isize);
                            if php_zend_type_core::value_is_nonzero(s as ::core::ffi::c_int) {
                                if tp > &raw mut name as *mut ::core::ffi::c_char as *mut uint8_t {
                                    in_v6_break = 0 as ::core::ffi::c_int;
                                    *tp.offset(0 as ::core::ffi::c_int as isize) =
                                        ':' as i32 as uint8_t;
                                    tp = tp.offset(1);
                                }
                                tp = tp.offset(ap_php_snprintf(
                                    tp as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                        as size_t)
                                        .wrapping_sub(tp.offset_from(
                                            &raw mut name as *mut ::core::ffi::c_char
                                                as *mut uint8_t,
                                        )
                                            as ::core::ffi::c_long
                                            as size_t),
                                    b"%x\0" as *const u8 as *const ::core::ffi::c_char,
                                    s as ::core::ffi::c_int,
                                ) as isize);
                            } else if php_zend_type_core::value_is_zero(have_v6_break) {
                                have_v6_break = 1 as ::core::ffi::c_int;
                                in_v6_break = 1 as ::core::ffi::c_int;
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                            } else if php_zend_type_core::value_is_zero(in_v6_break) {
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    '0' as i32 as uint8_t;
                                tp = tp.offset(1);
                            }
                            i += 1;
                        }
                        if php_zend_type_core::value_is_nonzero(have_v6_break) && php_zend_type_core::value_is_nonzero(in_v6_break) {
                            *tp.offset(0 as ::core::ffi::c_int as isize) = ':' as i32 as uint8_t;
                            tp = tp.offset(1);
                        }
                        *tp.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as uint8_t;
                        add_assoc_string(
                            subarray,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            b"AAAA\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        add_assoc_string(
                            subarray,
                            b"ipv6\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut name as *mut ::core::ffi::c_char,
                        );
                        current_block = 6356445669134572965;
                    }
                }
                DNS_T_A6 => {
                    p = cp;
                    add_assoc_string(
                        subarray,
                        b"type\0" as *const u8 as *const ::core::ffi::c_char,
                        b"A6\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                        current_block = 3861118923295480020;
                    } else {
                        n = (*cp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            & 0xff as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(1);
                        add_assoc_long(
                            subarray,
                            b"masklen\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        tp = &raw mut name as *mut ::core::ffi::c_char as *mut uint8_t;
                        if n > 15 as ::core::ffi::c_long {
                            have_v6_break = 1 as ::core::ffi::c_int;
                            in_v6_break = 1 as ::core::ffi::c_int;
                            *tp.offset(0 as ::core::ffi::c_int as isize) = ':' as i32 as uint8_t;
                            tp = tp.offset(1);
                        }
                        if n % 16 as ::core::ffi::c_long > 8 as ::core::ffi::c_long {
                            if *cp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                if tp > &raw mut name as *mut ::core::ffi::c_char as *mut uint8_t {
                                    in_v6_break = 0 as ::core::ffi::c_int;
                                    *tp.offset(0 as ::core::ffi::c_int as isize) =
                                        ':' as i32 as uint8_t;
                                    tp = tp.offset(1);
                                }
                                ap_php_snprintf(
                                    tp as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                        as size_t)
                                        .wrapping_sub(tp.offset_from(
                                            &raw mut name as *mut ::core::ffi::c_char
                                                as *mut uint8_t,
                                        )
                                            as ::core::ffi::c_long
                                            as size_t),
                                    b"%x\0" as *const u8 as *const ::core::ffi::c_char,
                                    *cp.offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int
                                        & 0xff as ::core::ffi::c_int,
                                );
                            } else if php_zend_type_core::value_is_zero(have_v6_break) {
                                have_v6_break = 1 as ::core::ffi::c_int;
                                in_v6_break = 1 as ::core::ffi::c_int;
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                            } else if php_zend_type_core::value_is_zero(in_v6_break) {
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    '0' as i32 as uint8_t;
                                tp = tp.offset(1);
                            }
                            cp = cp.offset(1);
                        }
                        i = (n + 8 as ::core::ffi::c_long) / 16 as ::core::ffi::c_long;
                        loop {
                            if !(i < 8 as ::core::ffi::c_long) {
                                current_block = 5064563347926114487;
                                break;
                            }
                            if cp.offset(2 as ::core::ffi::c_int as isize) > end {
                                current_block = 3861118923295480020;
                                break;
                            }
                            let mut t_cp_10: *const ::core::ffi::c_uchar =
                                cp as *const ::core::ffi::c_uchar;
                            s = ((*t_cp_10.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int
                                | *t_cp_10.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                as u_short;
                            cp = cp.offset(NS_INT16SZ as isize);
                            if php_zend_type_core::value_is_nonzero(s as ::core::ffi::c_int) {
                                if tp > &raw mut name as *mut ::core::ffi::c_char as *mut uint8_t {
                                    in_v6_break = 0 as ::core::ffi::c_int;
                                    *tp.offset(0 as ::core::ffi::c_int as isize) =
                                        ':' as i32 as uint8_t;
                                    tp = tp.offset(1);
                                }
                                tp = tp.offset(ap_php_snprintf(
                                    tp as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                        as size_t)
                                        .wrapping_sub(tp.offset_from(
                                            &raw mut name as *mut ::core::ffi::c_char
                                                as *mut uint8_t,
                                        )
                                            as ::core::ffi::c_long
                                            as size_t),
                                    b"%x\0" as *const u8 as *const ::core::ffi::c_char,
                                    s as ::core::ffi::c_int,
                                ) as isize);
                            } else if php_zend_type_core::value_is_zero(have_v6_break) {
                                have_v6_break = 1 as ::core::ffi::c_int;
                                in_v6_break = 1 as ::core::ffi::c_int;
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                            } else if php_zend_type_core::value_is_zero(in_v6_break) {
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    ':' as i32 as uint8_t;
                                tp = tp.offset(1);
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    '0' as i32 as uint8_t;
                                tp = tp.offset(1);
                            }
                            i += 1;
                        }
                        match current_block {
                            3861118923295480020 => {}
                            _ => {
                                if php_zend_type_core::value_is_nonzero(have_v6_break) && php_zend_type_core::value_is_nonzero(in_v6_break) {
                                    *tp.offset(0 as ::core::ffi::c_int as isize) =
                                        ':' as i32 as uint8_t;
                                    tp = tp.offset(1);
                                }
                                *tp.offset(0 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as uint8_t;
                                add_assoc_string(
                                    subarray,
                                    b"ipv6\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut name as *mut ::core::ffi::c_char,
                                );
                                if cp < p.offset(dlen as ::core::ffi::c_int as isize) {
                                    n = dn_expand(
                                        &raw mut (*answer).qb2 as *mut uint8_t,
                                        end,
                                        cp,
                                        &raw mut name as *mut ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                            as usize)
                                            .wrapping_sub(2 as usize)
                                            as ::core::ffi::c_int,
                                    )
                                        as ::core::ffi::c_long;
                                    if n < 0 as ::core::ffi::c_long {
                                        current_block = 3861118923295480020;
                                    } else {
                                        cp = cp.offset(n as isize);
                                        add_assoc_string(
                                            subarray,
                                            b"chain\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut name as *mut ::core::ffi::c_char,
                                        );
                                        current_block = 6356445669134572965;
                                    }
                                } else {
                                    current_block = 6356445669134572965;
                                }
                            }
                        }
                    }
                }
                DNS_T_SRV => {
                    if cp.offset((3 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize) > end
                    {
                        current_block = 3861118923295480020;
                    } else {
                        add_assoc_string(
                            subarray,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            b"SRV\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        let mut t_cp_11: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_11.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_11.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"pri\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        let mut t_cp_12: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_12.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_12.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"weight\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        let mut t_cp_13: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_13.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_13.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"port\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        n = dn_expand(
                            &raw mut (*answer).qb2 as *mut uint8_t,
                            end,
                            cp,
                            &raw mut name as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
                                .wrapping_sub(2 as usize)
                                as ::core::ffi::c_int,
                        ) as ::core::ffi::c_long;
                        if n < 0 as ::core::ffi::c_long {
                            current_block = 3861118923295480020;
                        } else {
                            cp = cp.offset(n as isize);
                            add_assoc_string(
                                subarray,
                                b"target\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut name as *mut ::core::ffi::c_char,
                            );
                            current_block = 6356445669134572965;
                        }
                    }
                }
                DNS_T_NAPTR => {
                    if cp.offset((2 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize) > end
                    {
                        current_block = 3861118923295480020;
                    } else {
                        add_assoc_string(
                            subarray,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            b"NAPTR\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        let mut t_cp_14: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_14.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_14.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"order\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        let mut t_cp_15: *const ::core::ffi::c_uchar =
                            cp as *const ::core::ffi::c_uchar;
                        n = ((*t_cp_15.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int
                            | *t_cp_15.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                            as ::core::ffi::c_long;
                        cp = cp.offset(NS_INT16SZ as isize);
                        add_assoc_long(
                            subarray,
                            b"pref\0" as *const u8 as *const ::core::ffi::c_char,
                            n as zend_long,
                        );
                        if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                            current_block = 3861118923295480020;
                        } else {
                            n = (*cp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_long;
                            cp = cp.offset(1);
                            if cp.offset(n as isize) > end {
                                current_block = 3861118923295480020;
                            } else {
                                add_assoc_stringl(
                                    subarray,
                                    b"flags\0" as *const u8 as *const ::core::ffi::c_char,
                                    cp as *mut ::core::ffi::c_char,
                                    n as size_t,
                                );
                                cp = cp.offset(n as isize);
                                if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                                    current_block = 3861118923295480020;
                                } else {
                                    n = (*cp.offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int
                                        & 0xff as ::core::ffi::c_int)
                                        as ::core::ffi::c_long;
                                    cp = cp.offset(1);
                                    if cp.offset(n as isize) > end {
                                        current_block = 3861118923295480020;
                                    } else {
                                        add_assoc_stringl(
                                            subarray,
                                            b"services\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            cp as *mut ::core::ffi::c_char,
                                            n as size_t,
                                        );
                                        cp = cp.offset(n as isize);
                                        if cp.offset(1 as ::core::ffi::c_int as isize) > end {
                                            current_block = 3861118923295480020;
                                        } else {
                                            n = (*cp.offset(0 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int
                                                & 0xff as ::core::ffi::c_int)
                                                as ::core::ffi::c_long;
                                            cp = cp.offset(1);
                                            if cp.offset(n as isize) > end {
                                                current_block = 3861118923295480020;
                                            } else {
                                                add_assoc_stringl(
                                                    subarray,
                                                    b"regex\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    cp as *mut ::core::ffi::c_char,
                                                    n as size_t,
                                                );
                                                cp = cp.offset(n as isize);
                                                n = dn_expand(
                                                    &raw mut (*answer).qb2 as *mut uint8_t,
                                                    end,
                                                    cp,
                                                    &raw mut name as *mut ::core::ffi::c_char,
                                                    (::core::mem::size_of::<
                                                        [::core::ffi::c_char; 1024],
                                                    >(
                                                    )
                                                        as usize)
                                                        .wrapping_sub(2 as usize)
                                                        as ::core::ffi::c_int,
                                                )
                                                    as ::core::ffi::c_long;
                                                if n < 0 as ::core::ffi::c_long {
                                                    current_block = 3861118923295480020;
                                                } else {
                                                    cp = cp.offset(n as isize);
                                                    add_assoc_string(
                                                        subarray,
                                                        b"replacement\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut name as *mut ::core::ffi::c_char,
                                                    );
                                                    current_block = 6356445669134572965;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {
                    zval_ptr_dtor(subarray as *mut zval);
                    (*subarray).u1.type_info = IS_UNDEF as uint32_t;
                    cp = cp.offset(dlen as ::core::ffi::c_int as isize);
                    current_block = 6356445669134572965;
                }
            }
            match current_block {
                3861118923295480020 => {}
                _ => {
                    match current_block {
                        7569244062777902278 => {
                            if type_0 as ::core::ffi::c_int == DNS_T_CNAME {
                                add_assoc_string(
                                    subarray,
                                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                                    b"CNAME\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            current_block = 13531962572852360627;
                        }
                        _ => {}
                    }
                    match current_block {
                        13531962572852360627 => {
                            if type_0 as ::core::ffi::c_int == DNS_T_NS {
                                add_assoc_string(
                                    subarray,
                                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                                    b"NS\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            current_block = 5195885391732876997;
                        }
                        _ => {}
                    }
                    match current_block {
                        5195885391732876997 => {
                            if type_0 as ::core::ffi::c_int == DNS_T_PTR {
                                add_assoc_string(
                                    subarray,
                                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                                    b"PTR\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            n = dn_expand(
                                &raw mut (*answer).qb2 as *mut uint8_t,
                                end,
                                cp,
                                &raw mut name as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
                                    .wrapping_sub(2 as usize)
                                    as ::core::ffi::c_int,
                            ) as ::core::ffi::c_long;
                            if n < 0 as ::core::ffi::c_long {
                                current_block = 3861118923295480020;
                            } else {
                                cp = cp.offset(n as isize);
                                add_assoc_string(
                                    subarray,
                                    b"target\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut name as *mut ::core::ffi::c_char,
                                );
                                current_block = 6356445669134572965;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        3861118923295480020 => {}
                        _ => return cp,
                    }
                }
            }
        }
    }
    zval_ptr_dtor(subarray as *mut zval);
    (*subarray).u1.type_info = IS_UNDEF as uint32_t;
    return ::core::ptr::null_mut::<uint8_t>();
}
#[no_mangle]
pub unsafe extern "C" fn zif_dns_get_record(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut type_param: zend_long = PHP_DNS_ANY as zend_long;
    let mut authns: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut addtl: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut type_to_fetch: ::core::ffi::c_int = 0;
    let mut dns_errno: ::core::ffi::c_int = 0;
    let mut state: __res_state = __res_state {
        retrans: 0,
        retry: 0,
        options: 0,
        nscount: 0,
        nsaddr_list: [sockaddr_in {
            sin_family: 0,
            sin_port: 0,
            sin_addr: in_addr { s_addr: 0 },
            sin_zero: [0; 8],
        }; 3],
        id: 0,
        dnsrch: [::core::ptr::null_mut::<::core::ffi::c_char>(); 7],
        defdname: [0; 256],
        pfcode: 0,
        ndots_nsort_ipv6_unavail_unused: [0; 4],
        sort_list: [C2RustUnnamed_18 {
            addr: in_addr { s_addr: 0 },
            mask: 0,
        }; 10],
        __glibc_unused_qhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        __glibc_unused_rhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        res_h_errno: 0,
        _vcsock: 0,
        _flags: 0,
        _u: C2RustUnnamed_16 { pad: [0; 52] },
    };
    let mut handle: *mut __res_state = &raw mut state;
    let mut hp: *mut HEADER = ::core::ptr::null_mut::<HEADER>();
    let mut answer: querybuf = querybuf {
        qb1: {
            let mut init = HEADER {
                id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount: [0;
                    12],
            };
            init.set_id(0 as ::core::ffi::c_uint);
            init.set_rd(0);
            init.set_tc(0);
            init.set_aa(0);
            init.set_opcode(0);
            init.set_qr(0);
            init.set_rcode(0);
            init.set_cd(0);
            init.set_ad(0);
            init.set_unused(0);
            init.set_ra(0);
            init.set_qdcount(0);
            init.set_ancount(0);
            init.set_nscount(0);
            init.set_arcount(0);
            init
        },
    };
    let mut cp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut end: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut n: ::core::ffi::c_int = 0;
    let mut qd: ::core::ffi::c_int = 0;
    let mut an: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ar: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut type_0: ::core::ffi::c_int = 0;
    let mut first_query: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut store_results: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut raw: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_156: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_156 = 10975999085361321042;
            } else {
                current_block_156 = 2719512138335094285;
            }
        } else {
            current_block_156 = 2719512138335094285;
        }
        match current_block_156 {
            10975999085361321042 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut hostname,
                    &raw mut hostname_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_156 = 10975999085361321042;
                        } else {
                            current_block_156 = 13281731871476506071;
                        }
                    } else {
                        current_block_156 = 13281731871476506071;
                    }
                    match current_block_156 {
                        10975999085361321042 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut type_param,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_156 = 10975999085361321042;
                                    } else {
                                        current_block_156 = 54079586644752974;
                                    }
                                } else {
                                    current_block_156 = 54079586644752974;
                                }
                                match current_block_156 {
                                    10975999085361321042 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut authns,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_156 = 10975999085361321042;
                                            } else {
                                                current_block_156 = 3575278370434307847;
                                            }
                                        } else {
                                            current_block_156 = 3575278370434307847;
                                        }
                                        match current_block_156 {
                                            10975999085361321042 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                zend_parse_arg_zval_deref(
                                                    _arg,
                                                    &raw mut addtl,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                _i = _i.wrapping_add(1);
                                                if _optional {
                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        current_block_156 = 10975999085361321042;
                                                    } else {
                                                        current_block_156 = 7761909515536616543;
                                                    }
                                                } else {
                                                    current_block_156 = 7761909515536616543;
                                                }
                                                match current_block_156 {
                                                    10975999085361321042 => {}
                                                    _ => {
                                                        _real_arg = _real_arg.offset(1);
                                                        _arg = _real_arg;
                                                        if !zend_parse_arg_bool(
                                                            _arg,
                                                            &raw mut raw,
                                                            &raw mut _dummy,
                                                            0 as ::core::ffi::c_int != 0,
                                                            _i,
                                                        )
                                                            as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            _expected_type =
                                                                (if 0 as ::core::ffi::c_int != 0 {
                                                                    Z_EXPECTED_BOOL_OR_NULL
                                                                        as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_BOOL
                                                                        as ::core::ffi::c_int
                                                                })
                                                                    as zend_expected_type;
                                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(authns.is_null()) {
        authns = zend_try_array_init(authns);
        if php_zend_type_core::ptr_is_absent(authns.is_null()) {
            return;
        }
    }
    if php_zend_type_core::ptr_is_present(addtl.is_null()) {
        addtl = zend_try_array_init(addtl);
        if php_zend_type_core::ptr_is_absent(addtl.is_null()) {
            return;
        }
    }
    if !raw {
        if type_param & !PHP_DNS_ALL as zend_long != 0 && type_param != PHP_DNS_ANY as zend_long {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a DNS_* constant\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    } else if type_param < 1 as zend_long || type_param > 0xffff as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 1 and 65535 when argument #5 ($raw) is true\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr_4: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_4: *mut zval = return_value;
    (*__z_4).value.arr = __arr_4 as *mut zend_array;
    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
    if raw {
        type_0 = -(1 as ::core::ffi::c_int);
    } else if type_param == PHP_DNS_ANY as zend_long {
        type_0 = PHP_DNS_NUM_TYPES + 1 as ::core::ffi::c_int;
    } else {
        type_0 = 0 as ::core::ffi::c_int;
    }
    let mut current_block_306: u64;
    while type_0
        < (if php_zend_type_core::ptr_is_present(addtl.is_null()) {
            PHP_DNS_NUM_TYPES + 2 as ::core::ffi::c_int
        } else {
            PHP_DNS_NUM_TYPES
        })
        || php_zend_type_core::value_is_nonzero(first_query)
    {
        first_query = 0 as ::core::ffi::c_int;
        match type_0 {
            -1 => {
                type_to_fetch = type_param as ::core::ffi::c_int;
                type_0 = PHP_DNS_NUM_TYPES - 1 as ::core::ffi::c_int;
                current_block_306 = 7929919437805978889;
            }
            0 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_A as zend_long) {
                    DNS_T_A
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            1 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_NS as zend_long) {
                    DNS_T_NS
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            2 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_CNAME as zend_long) {
                    DNS_T_CNAME
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            3 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_SOA as zend_long) {
                    DNS_T_SOA
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            4 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_PTR as zend_long) {
                    DNS_T_PTR
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            5 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_HINFO as zend_long) {
                    DNS_T_HINFO
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            6 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_MX as zend_long) {
                    DNS_T_MX
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            7 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_TXT as zend_long) {
                    DNS_T_TXT
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            8 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_AAAA as zend_long) {
                    DNS_T_AAAA
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            9 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_SRV as zend_long) {
                    DNS_T_SRV
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            10 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_NAPTR as zend_long) {
                    DNS_T_NAPTR
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            11 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_A6 as zend_long) {
                    DNS_T_A6
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            12 => {
                type_to_fetch = if php_zend_type_core::flags_any_set(type_param, PHP_DNS_CAA as zend_long) {
                    DNS_T_CAA
                } else {
                    0 as ::core::ffi::c_int
                };
                current_block_306 = 7929919437805978889;
            }
            PHP_DNS_NUM_TYPES => {
                store_results = 0 as ::core::ffi::c_int;
                current_block_306 = 16167632229894708628;
            }
            14 | _ => {
                type_to_fetch = DNS_T_ANY;
                current_block_306 = 7929919437805978889;
            }
        }
        match current_block_306 {
            7929919437805978889 => {
                if php_zend_type_core::value_is_nonzero(type_to_fetch) {
                    memset(
                        &raw mut state as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<__res_state>() as size_t,
                    );
                    if __res_ninit(handle as res_state) != 0 {
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    n = res_nsearch(
                        handle as res_state,
                        hostname,
                        ns_c_in as ::core::ffi::c_int,
                        type_to_fetch,
                        &raw mut answer.qb2 as *mut ::core::ffi::c_uchar,
                        ::core::mem::size_of::<querybuf>() as ::core::ffi::c_int,
                    );
                    if n < 0 as ::core::ffi::c_int {
                        dns_errno = (*handle).res_h_errno;
                        __res_nclose(handle as res_state);
                        _php_dns_free_res(handle);
                        match dns_errno {
                            NO_DATA | HOST_NOT_FOUND => {}
                            NO_RECOVERY => {
                                current_block_306 = 9873497501202559491;
                                match current_block_306 {
                                    4792982425046103794 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"DNS Query failed\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    17335154989847396535 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"A temporary server error occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    _ => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"An unexpected server failure occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                zend_array_destroy((*return_value).value.arr as *mut HashTable);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                            TRY_AGAIN => {
                                current_block_306 = 17335154989847396535;
                                match current_block_306 {
                                    4792982425046103794 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"DNS Query failed\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    17335154989847396535 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"A temporary server error occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    _ => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"An unexpected server failure occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                zend_array_destroy((*return_value).value.arr as *mut HashTable);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                            _ => {
                                current_block_306 = 4792982425046103794;
                                match current_block_306 {
                                    4792982425046103794 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"DNS Query failed\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    17335154989847396535 => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"A temporary server error occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    _ => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"An unexpected server failure occurred.\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                zend_array_destroy((*return_value).value.arr as *mut HashTable);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                        }
                    } else {
                        cp = (&raw mut answer.qb2 as *mut uint8_t).offset(HFIXEDSZ as isize);
                        end = (&raw mut answer.qb2 as *mut uint8_t).offset(n as isize);
                        hp = &raw mut answer as *mut HEADER;
                        qd = __bswap_16((*hp).qdcount() as __uint16_t) as ::core::ffi::c_int;
                        an = __bswap_16((*hp).ancount() as __uint16_t) as ::core::ffi::c_int;
                        ns = __bswap_16((*hp).nscount() as __uint16_t) as ::core::ffi::c_int;
                        ar = __bswap_16((*hp).arcount() as __uint16_t) as ::core::ffi::c_int;
                        loop {
                            let fresh0 = qd;
                            qd = qd - 1;
                            if !(fresh0 > 0 as ::core::ffi::c_int) {
                                break;
                            }
                            n = dn_skipname(cp, end);
                            if n < 0 as ::core::ffi::c_int {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Unable to parse DNS data received\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                zend_array_destroy((*return_value).value.arr as *mut HashTable);
                                __res_nclose(handle as res_state);
                                _php_dns_free_res(handle);
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                return;
                            }
                            cp = cp.offset((n + QFIXEDSZ) as isize);
                        }
                        loop {
                            let fresh1 = an;
                            an = an - 1;
                            if !(php_zend_type_core::value_is_nonzero(fresh1) && php_zend_type_core::ptr_is_present(cp.is_null()) && cp < end) {
                                break;
                            }
                            let mut retval: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            cp = php_parserr(
                                cp,
                                end,
                                &raw mut answer,
                                type_to_fetch,
                                store_results,
                                raw,
                                &raw mut retval,
                            );
                            if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF
                                && php_zend_type_core::value_is_nonzero(store_results)
                            {
                                add_next_index_zval(return_value, &raw mut retval);
                            }
                        }
                        if php_zend_type_core::ptr_is_present(authns.is_null()) || php_zend_type_core::ptr_is_present(addtl.is_null()) {
                            loop {
                                let fresh2 = ns;
                                ns = ns - 1;
                                if !(fresh2 > 0 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(cp.is_null()) && cp < end)
                                {
                                    break;
                                }
                                let mut retval_0: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                cp = php_parserr(
                                    cp,
                                    end,
                                    &raw mut answer,
                                    DNS_T_ANY,
                                    (authns != NULL_0 as *mut zval) as ::core::ffi::c_int,
                                    raw,
                                    &raw mut retval_0,
                                );
                                if zval_get_type(&raw mut retval_0) as ::core::ffi::c_int
                                    != IS_UNDEF
                                {
                                    add_next_index_zval(authns, &raw mut retval_0);
                                }
                            }
                        }
                        if php_zend_type_core::ptr_is_present(addtl.is_null()) {
                            loop {
                                let fresh3 = ar;
                                ar = ar - 1;
                                if !(fresh3 > 0 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(cp.is_null()) && cp < end)
                                {
                                    break;
                                }
                                let mut retval_1: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                cp = php_parserr(
                                    cp,
                                    end,
                                    &raw mut answer,
                                    DNS_T_ANY,
                                    1 as ::core::ffi::c_int,
                                    raw,
                                    &raw mut retval_1,
                                );
                                if zval_get_type(&raw mut retval_1) as ::core::ffi::c_int
                                    != IS_UNDEF
                                {
                                    add_next_index_zval(addtl, &raw mut retval_1);
                                }
                            }
                        }
                        __res_nclose(handle as res_state);
                        _php_dns_free_res(handle);
                    }
                }
            }
            _ => {}
        }
        type_0 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_dns_get_mx(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hostname_len: size_t = 0;
    let mut mx_list: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut weight_list: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut count: ::core::ffi::c_int = 0;
    let mut qdc: ::core::ffi::c_int = 0;
    let mut type_0: u_short = 0;
    let mut weight: u_short = 0;
    let mut answer: querybuf = querybuf {
        qb1: {
            let mut init = HEADER {
                id_rd_tc_aa_opcode_qr_rcode_cd_ad_unused_ra_qdcount_ancount_nscount_arcount: [0;
                    12],
            };
            init.set_id(0 as ::core::ffi::c_uint);
            init.set_rd(0);
            init.set_tc(0);
            init.set_aa(0);
            init.set_opcode(0);
            init.set_qr(0);
            init.set_rcode(0);
            init.set_cd(0);
            init.set_ad(0);
            init.set_unused(0);
            init.set_ra(0);
            init.set_qdcount(0);
            init.set_ancount(0);
            init.set_nscount(0);
            init.set_arcount(0);
            init
        },
    };
    let mut buf: [::core::ffi::c_char; 1024] = [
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
    let mut hp: *mut HEADER = ::core::ptr::null_mut::<HEADER>();
    let mut cp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut end: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut state: __res_state = __res_state {
        retrans: 0,
        retry: 0,
        options: 0,
        nscount: 0,
        nsaddr_list: [sockaddr_in {
            sin_family: 0,
            sin_port: 0,
            sin_addr: in_addr { s_addr: 0 },
            sin_zero: [0; 8],
        }; 3],
        id: 0,
        dnsrch: [::core::ptr::null_mut::<::core::ffi::c_char>(); 7],
        defdname: [0; 256],
        pfcode: 0,
        ndots_nsort_ipv6_unavail_unused: [0; 4],
        sort_list: [C2RustUnnamed_18 {
            addr: in_addr { s_addr: 0 },
            mask: 0,
        }; 10],
        __glibc_unused_qhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        __glibc_unused_rhook: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        res_h_errno: 0,
        _vcsock: 0,
        _flags: 0,
        _u: C2RustUnnamed_16 { pad: [0; 52] },
    };
    let mut handle: *mut __res_state = &raw mut state;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_98: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_98 = 14116432890150942211;
            } else {
                current_block_98 = 11194104282611034094;
            }
        } else {
            current_block_98 = 11194104282611034094;
        }
        match current_block_98 {
            14116432890150942211 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut hostname,
                    &raw mut hostname_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_98 = 14116432890150942211;
                        } else {
                            current_block_98 = 5892776923941496671;
                        }
                    } else {
                        current_block_98 = 5892776923941496671;
                    }
                    match current_block_98 {
                        14116432890150942211 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut mx_list,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_98 = 14116432890150942211;
                                } else {
                                    current_block_98 = 10007731352114176167;
                                }
                            } else {
                                current_block_98 = 10007731352114176167;
                            }
                            match current_block_98 {
                                14116432890150942211 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    zend_parse_arg_zval_deref(
                                        _arg,
                                        &raw mut weight_list,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    mx_list = zend_try_array_init(mx_list);
    if php_zend_type_core::ptr_is_absent(mx_list.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present(weight_list.is_null()) {
        weight_list = zend_try_array_init(weight_list);
        if php_zend_type_core::ptr_is_absent(weight_list.is_null()) {
            return;
        }
    }
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<__res_state>() as size_t,
    );
    if __res_ninit(handle as res_state) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    i = res_nsearch(
        handle as res_state,
        hostname,
        ns_c_in as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
        &raw mut answer.qb2 as *mut ::core::ffi::c_uchar,
        ::core::mem::size_of::<querybuf>() as ::core::ffi::c_int,
    );
    if i < 0 as ::core::ffi::c_int {
        __res_nclose(handle as res_state);
        _php_dns_free_res(handle);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    hp = &raw mut answer as *mut HEADER;
    cp = (&raw mut answer.qb2 as *mut uint8_t).offset(HFIXEDSZ as isize);
    end = (&raw mut answer.qb2 as *mut uint8_t).offset(i as isize);
    qdc = __bswap_16((*hp).qdcount() as __uint16_t) as ::core::ffi::c_int;
    loop {
        let fresh4 = qdc;
        qdc = qdc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh4)) {
            break;
        }
        i = dn_skipname(cp, end);
        if i < 0 as ::core::ffi::c_int {
            __res_nclose(handle as res_state);
            _php_dns_free_res(handle);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        cp = cp.offset((i + QFIXEDSZ) as isize);
    }
    count = __bswap_16((*hp).ancount() as __uint16_t) as ::core::ffi::c_int;
    loop {
        count -= 1;
        if !(count >= 0 as ::core::ffi::c_int && cp < end) {
            break;
        }
        i = dn_skipname(cp, end);
        if i < 0 as ::core::ffi::c_int {
            __res_nclose(handle as res_state);
            _php_dns_free_res(handle);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        cp = cp.offset(i as isize);
        let mut t_cp: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        type_0 = ((*t_cp.offset(0 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *t_cp.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
            as u_short;
        cp = cp.offset(NS_INT16SZ as isize);
        cp = cp.offset((INT16SZ + INT32SZ) as isize);
        let mut t_cp_0: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
        i = (*t_cp_0.offset(0 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
            | *t_cp_0.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int;
        cp = cp.offset(NS_INT16SZ as isize);
        if type_0 as ::core::ffi::c_int != DNS_T_MX {
            cp = cp.offset(i as isize);
        } else {
            let mut t_cp_1: *const ::core::ffi::c_uchar = cp as *const ::core::ffi::c_uchar;
            weight = ((*t_cp_1.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | *t_cp_1.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                    as ::core::ffi::c_int) as u_short;
            cp = cp.offset(NS_INT16SZ as isize);
            i = dn_expand(
                &raw mut answer.qb2 as *mut uint8_t,
                end,
                cp,
                &raw mut buf as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
            if i < 0 as ::core::ffi::c_int {
                __res_nclose(handle as res_state);
                _php_dns_free_res(handle);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            cp = cp.offset(i as isize);
            add_next_index_string(mx_list, &raw mut buf as *mut ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present(weight_list.is_null()) {
                add_next_index_long(weight_list, weight as zend_long);
            }
        }
    }
    __res_nclose(handle as res_state);
    _php_dns_free_res(handle);
    (*return_value).u1.type_info = (if zend_hash_num_elements((*mx_list).value.arr) != 0 as uint32_t
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAXFQDNLEN: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_DNS_A: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_DNS_NS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_DNS_CNAME: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_DNS_SOA: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_DNS_PTR: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const PHP_DNS_HINFO: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHP_DNS_CAA: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const PHP_DNS_MX: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const PHP_DNS_TXT: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const PHP_DNS_A6: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const PHP_DNS_SRV: ::core::ffi::c_int = 0x2000000 as ::core::ffi::c_int;
pub const PHP_DNS_NAPTR: ::core::ffi::c_int = 0x4000000 as ::core::ffi::c_int;
pub const PHP_DNS_AAAA: ::core::ffi::c_int = 0x8000000 as ::core::ffi::c_int;
pub const PHP_DNS_ANY: ::core::ffi::c_int = 0x10000000 as ::core::ffi::c_int;
pub const PHP_DNS_NUM_TYPES: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const PHP_DNS_ALL: ::core::ffi::c_int = PHP_DNS_A
    | PHP_DNS_NS
    | PHP_DNS_CNAME
    | PHP_DNS_SOA
    | PHP_DNS_PTR
    | PHP_DNS_HINFO
    | PHP_DNS_CAA
    | PHP_DNS_MX
    | PHP_DNS_TXT
    | PHP_DNS_A6
    | PHP_DNS_SRV
    | PHP_DNS_NAPTR
    | PHP_DNS_AAAA;
