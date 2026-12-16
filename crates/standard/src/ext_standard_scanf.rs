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
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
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
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_index_double(arg: *mut zval, index: zend_ulong, d: ::core::ffi::c_double);
    fn add_index_string(arg: *mut zval, index: zend_ulong, str: *const ::core::ffi::c_char);
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn zend_try_assign_typed_ref_long(ref_0: *mut zend_reference, lval: zend_long) -> zend_result;
    fn zend_try_assign_typed_ref_double(
        ref_0: *mut zend_reference,
        dval: ::core::ffi::c_double,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_string(
        ref_0: *mut zend_reference,
        string: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_stringl(
        ref_0: *mut zend_reference,
        string: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn convert_to_null(op: *mut zval);
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
    pub u1: C2RustUnnamed_1,
    pub u2: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub union C2RustUnnamed_1 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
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
    pub ww: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_15,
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
    pub u: C2RustUnnamed_7,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_5,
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
pub union C2RustUnnamed_5 {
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
    pub u: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub v: C2RustUnnamed_8,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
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
    pub c2rust_unnamed: C2RustUnnamed_14,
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
    pub c2rust_unnamed_0: C2RustUnnamed_13,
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
    pub c2rust_unnamed_1: C2RustUnnamed_12,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub user: C2RustUnnamed_11,
    pub internal: C2RustUnnamed_10,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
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
pub union C2RustUnnamed_12 {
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
pub union C2RustUnnamed_13 {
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
pub union C2RustUnnamed_14 {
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
pub struct C2RustUnnamed_15 {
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
pub type int_string_formater = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        *mut *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> zend_long,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CharSet {
    pub exclude: ::core::ffi::c_int,
    pub nchars: ::core::ffi::c_int,
    pub chars: *mut ::core::ffi::c_char,
    pub nranges: ::core::ffi::c_int,
    pub ranges: *mut Range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Range {
    pub start: ::core::ffi::c_char,
    pub end: ::core::ffi::c_char,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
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
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
pub const SCAN_NOSKIP: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const SCAN_SUPPRESS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const SCAN_UNSIGNED: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const SCAN_WIDTH: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const SCAN_SIGNOK: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const SCAN_NODIGITS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const SCAN_NOZERO: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const SCAN_XOK: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const SCAN_PTOK: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const SCAN_EXPOK: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
unsafe extern "C" fn BuildCharSet(
    mut cset: *mut CharSet,
    mut format: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start: ::core::ffi::c_char = 0;
    let mut nranges: ::core::ffi::c_int = 0;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    memset(
        cset as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<CharSet>() as size_t,
    );
    ch = format;
    if *ch as ::core::ffi::c_int == '^' as i32 {
        (*cset).exclude = 1 as ::core::ffi::c_int;
        format = format.offset(1);
        ch = format;
    }
    end = format.offset(1 as ::core::ffi::c_int as isize);
    if *ch as ::core::ffi::c_int == ']' as i32 {
        let fresh33 = end;
        end = end.offset(1);
        ch = fresh33;
    }
    nranges = 0 as ::core::ffi::c_int;
    while *ch as ::core::ffi::c_int != ']' as i32 {
        if *ch as ::core::ffi::c_int == '-' as i32 {
            nranges += 1;
        }
        let fresh34 = end;
        end = end.offset(1);
        ch = fresh34;
    }
    (*cset).chars = _safe_emalloc(
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        (end.offset_from(format) as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_char;
    if nranges > 0 as ::core::ffi::c_int {
        (*cset).ranges = _safe_emalloc(
            ::core::mem::size_of::<Range>() as size_t,
            nranges as size_t,
            0 as size_t,
        ) as *mut Range as *mut Range;
    } else {
        (*cset).ranges = ::core::ptr::null_mut::<Range>();
    }
    (*cset).nranges = 0 as ::core::ffi::c_int;
    (*cset).nchars = (*cset).nranges;
    let fresh35 = format;
    format = format.offset(1);
    ch = fresh35;
    start = *ch;
    if *ch as ::core::ffi::c_int == ']' as i32 || *ch as ::core::ffi::c_int == '-' as i32 {
        let fresh36 = (*cset).nchars;
        (*cset).nchars = (*cset).nchars + 1;
        *(*cset).chars.offset(fresh36 as isize) = *ch;
        let fresh37 = format;
        format = format.offset(1);
        ch = fresh37;
    }
    while *ch as ::core::ffi::c_int != ']' as i32 {
        if *format as ::core::ffi::c_int == '-' as i32 {
            start = *ch;
        } else if *ch as ::core::ffi::c_int == '-' as i32 {
            if *format as ::core::ffi::c_int == ']' as i32 {
                let fresh38 = (*cset).nchars;
                (*cset).nchars = (*cset).nchars + 1;
                *(*cset).chars.offset(fresh38 as isize) = start;
                let fresh39 = (*cset).nchars;
                (*cset).nchars = (*cset).nchars + 1;
                *(*cset).chars.offset(fresh39 as isize) = *ch;
            } else {
                let fresh40 = format;
                format = format.offset(1);
                ch = fresh40;
                if (start as ::core::ffi::c_int) < *ch as ::core::ffi::c_int {
                    (*(*cset).ranges.offset((*cset).nranges as isize)).start = start;
                    (*(*cset).ranges.offset((*cset).nranges as isize)).end = *ch;
                } else {
                    (*(*cset).ranges.offset((*cset).nranges as isize)).start = *ch;
                    (*(*cset).ranges.offset((*cset).nranges as isize)).end = start;
                }
                (*cset).nranges += 1;
            }
        } else {
            let fresh41 = (*cset).nchars;
            (*cset).nchars = (*cset).nchars + 1;
            *(*cset).chars.offset(fresh41 as isize) = *ch;
        }
        let fresh42 = format;
        format = format.offset(1);
        ch = fresh42;
    }
    return format;
}
unsafe extern "C" fn CharInSet(
    mut cset: *mut CharSet,
    mut c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ch: ::core::ffi::c_char = c as ::core::ffi::c_char;
    let mut i: ::core::ffi::c_int = 0;
    let mut match_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < (*cset).nchars {
        if *(*cset).chars.offset(i as isize) as ::core::ffi::c_int == ch as ::core::ffi::c_int {
            match_0 = 1 as ::core::ffi::c_int;
            break;
        } else {
            i += 1;
        }
    }
    if match_0 == 0 {
        i = 0 as ::core::ffi::c_int;
        while i < (*cset).nranges {
            if (*(*cset).ranges.offset(i as isize)).start as ::core::ffi::c_int
                <= ch as ::core::ffi::c_int
                && ch as ::core::ffi::c_int
                    <= (*(*cset).ranges.offset(i as isize)).end as ::core::ffi::c_int
            {
                match_0 = 1 as ::core::ffi::c_int;
                break;
            } else {
                i += 1;
            }
        }
    }
    return if (*cset).exclude != 0 {
        (match_0 == 0) as ::core::ffi::c_int
    } else {
        match_0
    };
}
unsafe extern "C" fn ReleaseCharSet(mut cset: *mut CharSet) {
    _efree((*cset).chars as *mut ::core::ffi::c_void);
    if !(*cset).ranges.is_null() {
        _efree((*cset).ranges as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ValidateFormat(
    mut format: *mut ::core::ffi::c_char,
    mut numVars: ::core::ffi::c_int,
    mut totalSubs: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut gotXpg: ::core::ffi::c_int = 0;
    let mut gotSequential: ::core::ffi::c_int = 0;
    let mut value: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut flags: ::core::ffi::c_int = 0;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut staticAssign: [::core::ffi::c_int; 16] = [0; 16];
    let mut nassign: *mut ::core::ffi::c_int = &raw mut staticAssign as *mut ::core::ffi::c_int;
    let mut objIndex: ::core::ffi::c_int = 0;
    let mut xpgSize: ::core::ffi::c_int = 0;
    let mut nspace: ::core::ffi::c_int = STATIC_LIST_SIZE;
    if numVars > nspace {
        nassign = _safe_emalloc(
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
            numVars as size_t,
            0 as size_t,
        ) as *mut ::core::ffi::c_int;
        nspace = numVars;
    }
    i = 0 as ::core::ffi::c_int;
    while i < nspace {
        *nassign.offset(i as isize) = 0 as ::core::ffi::c_int;
        i += 1;
    }
    gotSequential = 0 as ::core::ffi::c_int;
    gotXpg = gotSequential;
    objIndex = gotXpg;
    xpgSize = objIndex;
    loop {
        if !(*format as ::core::ffi::c_int != '\0' as i32) {
            current_block = 54079586644752974;
            break;
        }
        let fresh0 = format;
        format = format.offset(1);
        ch = fresh0;
        flags = 0 as ::core::ffi::c_int;
        if *ch as ::core::ffi::c_int != '%' as i32 {
            continue;
        }
        let fresh1 = format;
        format = format.offset(1);
        ch = fresh1;
        if *ch as ::core::ffi::c_int == '%' as i32 {
            continue;
        }
        if *ch as ::core::ffi::c_int == '*' as i32 {
            flags |= SCAN_SUPPRESS;
            let fresh2 = format;
            format = format.offset(1);
            ch = fresh2;
        } else {
            if *(*__ctype_b_loc())
                .offset(*ch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                value = strtoull(
                    format.offset(-(1 as ::core::ffi::c_int as isize)),
                    &raw mut end,
                    10 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int;
                if *end as ::core::ffi::c_int != '$' as i32 {
                    current_block = 12318056043394793176;
                } else {
                    format = end.offset(1 as ::core::ffi::c_int as isize);
                    let fresh3 = format;
                    format = format.offset(1);
                    ch = fresh3;
                    gotXpg = 1 as ::core::ffi::c_int;
                    if gotSequential != 0 {
                        current_block = 1999548998663880205;
                    } else {
                        if value < 1 as ::core::ffi::c_int || numVars != 0 && value > numVars {
                            current_block = 4352731362152245107;
                            break;
                        }
                        if numVars == 0 as ::core::ffi::c_int {
                            if value > SCAN_MAX_ARGS {
                                current_block = 4352731362152245107;
                                break;
                            }
                            xpgSize = if xpgSize > value { xpgSize } else { value };
                        }
                        objIndex = value - 1 as ::core::ffi::c_int;
                        current_block = 8786624891922259153;
                    }
                }
            } else {
                current_block = 12318056043394793176;
            }
            match current_block {
                8786624891922259153 => {}
                _ => {
                    match current_block {
                        12318056043394793176 => {
                            gotSequential = 1 as ::core::ffi::c_int;
                            if gotXpg != 0 {
                                current_block = 1999548998663880205;
                            } else {
                                current_block = 8786624891922259153;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        8786624891922259153 => {}
                        _ => {
                            zend_value_error(
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                b"cannot mix \"%\" and \"%n$\" conversion specifiers\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block = 130097146015729854;
                            break;
                        }
                    }
                }
            }
        }
        if *(*__ctype_b_loc()).offset(*ch as zend_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            value = strtoull(
                format.offset(-(1 as ::core::ffi::c_int as isize)),
                &raw mut format,
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
            flags |= SCAN_WIDTH;
            let fresh4 = format;
            format = format.offset(1);
            ch = fresh4;
        }
        if *ch as ::core::ffi::c_int == 'l' as i32
            || *ch as ::core::ffi::c_int == 'L' as i32
            || *ch as ::core::ffi::c_int == 'h' as i32
        {
            let fresh5 = format;
            format = format.offset(1);
            ch = fresh5;
        }
        if flags & SCAN_SUPPRESS == 0 && numVars != 0 && objIndex >= numVars {
            current_block = 4352731362152245107;
            break;
        }
        match *ch as ::core::ffi::c_int {
            110 | 100 | 68 | 105 | 111 | 120 | 88 | 117 | 102 | 101 | 69 | 103 | 115 | 99 => {}
            91 => {
                if *format as ::core::ffi::c_int == '\0' as i32 {
                    current_block = 12142540439648236178;
                } else {
                    let fresh6 = format;
                    format = format.offset(1);
                    ch = fresh6;
                    if *ch as ::core::ffi::c_int == '^' as i32 {
                        if *format as ::core::ffi::c_int == '\0' as i32 {
                            current_block = 12142540439648236178;
                        } else {
                            let fresh7 = format;
                            format = format.offset(1);
                            ch = fresh7;
                            current_block = 14945149239039849694;
                        }
                    } else {
                        current_block = 14945149239039849694;
                    }
                    match current_block {
                        12142540439648236178 => {}
                        _ => {
                            if *ch as ::core::ffi::c_int == ']' as i32 {
                                if *format as ::core::ffi::c_int == '\0' as i32 {
                                    current_block = 12142540439648236178;
                                } else {
                                    let fresh8 = format;
                                    format = format.offset(1);
                                    ch = fresh8;
                                    current_block = 13281731871476506071;
                                }
                            } else {
                                current_block = 13281731871476506071;
                            }
                            match current_block {
                                12142540439648236178 => {}
                                _ => loop {
                                    if !(*ch as ::core::ffi::c_int != ']' as i32) {
                                        current_block = 3546145585875536353;
                                        break;
                                    }
                                    if *format as ::core::ffi::c_int == '\0' as i32 {
                                        current_block = 12142540439648236178;
                                        break;
                                    }
                                    let fresh9 = format;
                                    format = format.offset(1);
                                    ch = fresh9;
                                },
                            }
                        }
                    }
                }
                match current_block {
                    3546145585875536353 => {}
                    _ => {
                        zend_value_error(
                            b"Unmatched [ in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 130097146015729854;
                        break;
                    }
                }
            }
            _ => {
                zend_value_error(
                    b"Bad scan conversion character \"%c\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *ch as ::core::ffi::c_int,
                );
                current_block = 130097146015729854;
                break;
            }
        }
        if flags & SCAN_SUPPRESS == 0 {
            if objIndex >= nspace {
                value = nspace;
                if xpgSize != 0 {
                    nspace = xpgSize;
                } else {
                    nspace += STATIC_LIST_SIZE;
                }
                if nassign == &raw mut staticAssign as *mut ::core::ffi::c_int {
                    nassign = _safe_emalloc(
                        nspace as size_t,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        0 as size_t,
                    ) as *mut ::core::ffi::c_int;
                    i = 0 as ::core::ffi::c_int;
                    while i < STATIC_LIST_SIZE {
                        *nassign.offset(i as isize) = staticAssign[i as usize];
                        i += 1;
                    }
                } else {
                    nassign = _erealloc(
                        nassign as *mut ::core::ffi::c_void,
                        (nspace as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                    ) as *mut ::core::ffi::c_int;
                }
                i = value;
                while i < nspace {
                    *nassign.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            let ref mut fresh10 = *nassign.offset(objIndex as isize);
            *fresh10 += 1;
            objIndex += 1;
        }
    }
    match current_block {
        54079586644752974 => {
            if numVars == 0 as ::core::ffi::c_int {
                if xpgSize != 0 {
                    numVars = xpgSize;
                } else {
                    numVars = objIndex;
                }
            }
            if !totalSubs.is_null() {
                *totalSubs = numVars;
            }
            i = 0 as ::core::ffi::c_int;
            loop {
                if !(i < numVars) {
                    current_block = 8937240710477387595;
                    break;
                }
                if *nassign.offset(i as isize) > 1 as ::core::ffi::c_int {
                    zend_value_error(
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Variable is assigned by multiple \"%n$\" conversion specifiers\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 130097146015729854;
                    break;
                } else if xpgSize == 0 && *nassign.offset(i as isize) == 0 as ::core::ffi::c_int {
                    zend_value_error(
                        b"Variable is not assigned by any conversion specifiers\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 130097146015729854;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block {
                130097146015729854 => {}
                _ => {
                    if nassign != &raw mut staticAssign as *mut ::core::ffi::c_int {
                        _efree(nassign as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
                    }
                    return SUCCESS as ::core::ffi::c_int;
                }
            }
        }
        4352731362152245107 => {
            if gotXpg != 0 {
                zend_value_error(
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"\"%n$\" argument index out of range\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                zend_value_error(
                    b"Different numbers of variable names and field specifiers\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        _ => {}
    }
    if nassign != &raw mut staticAssign as *mut ::core::ffi::c_int {
        _efree(nassign as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
    return SCAN_ERROR_INVALID_FORMAT;
}
pub const STATIC_LIST_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_sscanf_internal(
    mut string: *mut ::core::ffi::c_char,
    mut format: *mut ::core::ffi::c_char,
    mut argCount: ::core::ffi::c_int,
    mut args: *mut zval,
    mut varStart: ::core::ffi::c_int,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut numVars: ::core::ffi::c_int = 0;
    let mut nconversions: ::core::ffi::c_int = 0;
    let mut totalVars: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut i: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut value: zend_long = 0;
    let mut objIndex: ::core::ffi::c_int = 0;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut baseString: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut current: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut op: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    let mut base: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut underflow: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut width: size_t = 0;
    let mut fn_0: int_string_formater = None;
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sch: ::core::ffi::c_char = 0;
    let mut flags: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 64] = [0; 64];
    if varStart > argCount || varStart < 0 as ::core::ffi::c_int {
        varStart = SCAN_MAX_ARGS + 1 as ::core::ffi::c_int;
    }
    numVars = argCount - varStart;
    if numVars < 0 as ::core::ffi::c_int {
        numVars = 0 as ::core::ffi::c_int;
    }
    if ValidateFormat(format, numVars, &raw mut totalVars) != SUCCESS as ::core::ffi::c_int {
        scan_set_error_return(numVars, return_value);
        return SCAN_ERROR_INVALID_FORMAT;
    }
    objIndex = if numVars != 0 {
        varStart
    } else {
        0 as ::core::ffi::c_int
    };
    if numVars != 0 {
        i = varStart;
        while i < argCount {
            i += 1;
        }
    }
    if numVars == 0 {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_1 { type_info: 0 },
            u2: C2RustUnnamed_0 { next: 0 },
        };
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        i = 0 as ::core::ffi::c_int;
        while i < totalVars {
            tmp.u1.type_info = IS_NULL as uint32_t;
            if add_next_index_zval(return_value, &raw mut tmp) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                scan_set_error_return(0 as ::core::ffi::c_int, return_value);
                return FAILURE as ::core::ffi::c_int;
            }
            i += 1;
        }
        varStart = 0 as ::core::ffi::c_int;
    }
    baseString = string;
    nconversions = 0 as ::core::ffi::c_int;
    's_180: while *format as ::core::ffi::c_int != '\0' as i32 {
        let fresh11 = format;
        format = format.offset(1);
        ch = fresh11;
        flags = 0 as ::core::ffi::c_int;
        if *(*__ctype_b_loc()).offset(*ch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            sch = *string;
            while *(*__ctype_b_loc())
                .offset(sch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                if *string as ::core::ffi::c_int == '\0' as i32 {
                    break 's_180;
                }
                string = string.offset(1);
                sch = *string;
            }
        } else {
            if !(*ch as ::core::ffi::c_int != '%' as i32) {
                let fresh12 = format;
                format = format.offset(1);
                ch = fresh12;
                if !(*ch as ::core::ffi::c_int == '%' as i32) {
                    if *ch as ::core::ffi::c_int == '*' as i32 {
                        flags |= SCAN_SUPPRESS;
                        let fresh13 = format;
                        format = format.offset(1);
                        ch = fresh13;
                    } else if *(*__ctype_b_loc())
                        .offset(*ch as zend_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        value = strtoull(
                            format.offset(-(1 as ::core::ffi::c_int as isize)),
                            &raw mut end,
                            10 as ::core::ffi::c_int,
                        ) as zend_long;
                        if *end as ::core::ffi::c_int == '$' as i32 {
                            format = end.offset(1 as ::core::ffi::c_int as isize);
                            let fresh14 = format;
                            format = format.offset(1);
                            ch = fresh14;
                            objIndex = (varStart as zend_long + value - 1 as zend_long)
                                as ::core::ffi::c_int;
                        }
                    }
                    if *(*__ctype_b_loc()).offset(*ch as zend_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        width = strtoull(
                            format.offset(-(1 as ::core::ffi::c_int as isize)),
                            &raw mut format,
                            10 as ::core::ffi::c_int,
                        ) as size_t;
                        let fresh15 = format;
                        format = format.offset(1);
                        ch = fresh15;
                    } else {
                        width = 0 as size_t;
                    }
                    if *ch as ::core::ffi::c_int == 'l' as i32
                        || *ch as ::core::ffi::c_int == 'L' as i32
                        || *ch as ::core::ffi::c_int == 'h' as i32
                    {
                        let fresh16 = format;
                        format = format.offset(1);
                        ch = fresh16;
                    }
                    match *ch as ::core::ffi::c_int {
                        110 => {
                            if flags & SCAN_SUPPRESS == 0 {
                                if numVars != 0 && objIndex >= argCount {
                                    current_block = 18002345992382212654;
                                } else {
                                    if numVars != 0 {
                                        let fresh17 = objIndex;
                                        objIndex = objIndex + 1;
                                        current = args.offset(fresh17 as isize);
                                        let mut current_block_75: u64;
                                        let mut _zv: *mut zval = current;
                                        if 1 as ::core::ffi::c_int != 0
                                            || (zval_get_type(_zv) as ::core::ffi::c_int
                                                == 10 as ::core::ffi::c_int)
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                        {
                                            let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                                            if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                zend_try_assign_typed_ref_long(
                                                    ref_0,
                                                    string.offset_from(baseString)
                                                        as ::core::ffi::c_long
                                                        as zend_long,
                                                );
                                                current_block_75 = 9879896046554623444;
                                            } else {
                                                _zv = &raw mut (*ref_0).val as *mut zval;
                                                current_block_75 = 726525485109251713;
                                            }
                                        } else {
                                            current_block_75 = 726525485109251713;
                                        }
                                        match current_block_75 {
                                            726525485109251713 => {
                                                zval_ptr_safe_dtor(_zv as *mut zval);
                                                let mut __z_0: *mut zval = _zv;
                                                (*__z_0).value.lval = string.offset_from(baseString)
                                                    as ::core::ffi::c_long
                                                    as zend_long;
                                                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                                            }
                                            _ => {}
                                        }
                                    } else {
                                        let fresh18 = objIndex;
                                        objIndex = objIndex + 1;
                                        add_index_long(
                                            return_value,
                                            fresh18 as zend_ulong,
                                            string.offset_from(baseString) as zend_long,
                                        );
                                    }
                                    current_block = 11869735117417356968;
                                }
                            } else {
                                current_block = 11869735117417356968;
                            }
                            match current_block {
                                18002345992382212654 => {}
                                _ => {
                                    nconversions += 1;
                                    continue;
                                }
                            }
                        }
                        100 | 68 => {
                            op = 'i' as i32 as ::core::ffi::c_char;
                            base = 10 as ::core::ffi::c_int;
                            fn_0 = ::core::mem::transmute::<
                                Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                                >,
                                int_string_formater,
                            >(Some(
                                strtoll
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                            ));
                        }
                        105 => {
                            op = 'i' as i32 as ::core::ffi::c_char;
                            base = 0 as ::core::ffi::c_int;
                            fn_0 = ::core::mem::transmute::<
                                Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                                >,
                                int_string_formater,
                            >(Some(
                                strtoll
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                            ));
                        }
                        111 => {
                            op = 'i' as i32 as ::core::ffi::c_char;
                            base = 8 as ::core::ffi::c_int;
                            fn_0 = ::core::mem::transmute::<
                                Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                                >,
                                int_string_formater,
                            >(Some(
                                strtoll
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                            ));
                        }
                        120 | 88 => {
                            op = 'i' as i32 as ::core::ffi::c_char;
                            base = 16 as ::core::ffi::c_int;
                            fn_0 = ::core::mem::transmute::<
                                Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                                >,
                                int_string_formater,
                            >(Some(
                                strtoll
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_longlong,
                            ));
                        }
                        117 => {
                            op = 'i' as i32 as ::core::ffi::c_char;
                            base = 10 as ::core::ffi::c_int;
                            flags |= SCAN_UNSIGNED;
                            fn_0 = ::core::mem::transmute::<
                                Option<
                                    unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_ulonglong,
                                >,
                                int_string_formater,
                            >(Some(
                                strtoull
                                    as unsafe extern "C" fn(
                                        *const ::core::ffi::c_char,
                                        *mut *mut ::core::ffi::c_char,
                                        ::core::ffi::c_int,
                                    )
                                        -> ::core::ffi::c_ulonglong,
                            ));
                        }
                        102 | 101 | 69 | 103 => {
                            op = 'f' as i32 as ::core::ffi::c_char;
                        }
                        115 => {
                            op = 's' as i32 as ::core::ffi::c_char;
                        }
                        99 => {
                            op = 's' as i32 as ::core::ffi::c_char;
                            flags |= SCAN_NOSKIP;
                            if 0 as size_t == width {
                                width = 1 as size_t;
                            }
                        }
                        91 => {
                            op = '[' as i32 as ::core::ffi::c_char;
                            flags |= SCAN_NOSKIP;
                        }
                        _ => {}
                    }
                    if *string as ::core::ffi::c_int == '\0' as i32 {
                        underflow = 1 as ::core::ffi::c_int;
                        break;
                    } else {
                        if flags & SCAN_NOSKIP == 0 {
                            while *string as ::core::ffi::c_int != '\0' as i32 {
                                sch = *string;
                                if *(*__ctype_b_loc()).offset(
                                    sch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                                ) as ::core::ffi::c_int
                                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                                        as ::core::ffi::c_int
                                    == 0
                                {
                                    break;
                                }
                                string = string.offset(1);
                            }
                            if *string as ::core::ffi::c_int == '\0' as i32 {
                                underflow = 1 as ::core::ffi::c_int;
                                break;
                            }
                        }
                        match op as ::core::ffi::c_int {
                            99 | 115 => {
                                if width == 0 as size_t {
                                    width = !(0 as ::core::ffi::c_int) as size_t;
                                }
                                end = string;
                                while *end as ::core::ffi::c_int != '\0' as i32 {
                                    sch = *end;
                                    if *(*__ctype_b_loc()).offset(
                                        sch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                                    ) as ::core::ffi::c_int
                                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                                            as ::core::ffi::c_int
                                        != 0
                                    {
                                        break;
                                    }
                                    end = end.offset(1);
                                    width = width.wrapping_sub(1);
                                    if width == 0 as size_t {
                                        break;
                                    }
                                }
                                if flags & SCAN_SUPPRESS == 0 {
                                    if numVars != 0 && objIndex >= argCount {
                                        current_block = 17599097503002835108;
                                    } else {
                                        if numVars != 0 {
                                            let fresh19 = objIndex;
                                            objIndex = objIndex + 1;
                                            current = args.offset(fresh19 as isize);
                                            let mut current_block_131: u64;
                                            let mut _zv_0: *mut zval = current;
                                            if 1 as ::core::ffi::c_int != 0
                                                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                                                    == 10 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                            {
                                                let mut ref_1: *mut zend_reference =
                                                    (*_zv_0).value.ref_0;
                                                if !(*ref_1).sources.ptr.is_null()
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    zend_try_assign_typed_ref_stringl(
                                                        ref_1,
                                                        string,
                                                        end.offset_from(string)
                                                            as ::core::ffi::c_long
                                                            as size_t,
                                                    );
                                                    current_block_131 = 2838755337219234678;
                                                } else {
                                                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                                                    current_block_131 = 10494165753505607199;
                                                }
                                            } else {
                                                current_block_131 = 10494165753505607199;
                                            }
                                            match current_block_131 {
                                                10494165753505607199 => {
                                                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                                                    let mut __z_1: *mut zval = _zv_0;
                                                    let mut __s: *mut zend_string = zend_string_init(
                                                        string,
                                                        end.offset_from(string)
                                                            as ::core::ffi::c_long
                                                            as size_t,
                                                        0 as ::core::ffi::c_int != 0,
                                                    )
                                                        as *mut zend_string;
                                                    (*__z_1).value.str_0 = __s as *mut zend_string;
                                                    (*__z_1).u1.type_info =
                                                        IS_STRING_EX as uint32_t;
                                                }
                                                _ => {}
                                            }
                                        } else {
                                            let fresh20 = objIndex;
                                            objIndex = objIndex + 1;
                                            add_index_stringl(
                                                return_value,
                                                fresh20 as zend_ulong,
                                                string,
                                                end.offset_from(string) as ::core::ffi::c_long
                                                    as size_t,
                                            );
                                        }
                                        current_block = 13331918191865804447;
                                    }
                                } else {
                                    current_block = 13331918191865804447;
                                }
                                match current_block {
                                    17599097503002835108 => {}
                                    _ => {
                                        string = end;
                                    }
                                }
                            }
                            91 => {
                                let mut cset: CharSet = CharSet {
                                    exclude: 0,
                                    nchars: 0,
                                    chars: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    nranges: 0,
                                    ranges: ::core::ptr::null_mut::<Range>(),
                                };
                                if width == 0 as size_t {
                                    width = !(0 as ::core::ffi::c_int) as size_t;
                                }
                                end = string;
                                format = BuildCharSet(&raw mut cset, format);
                                while *end as ::core::ffi::c_int != '\0' as i32 {
                                    sch = *end;
                                    if CharInSet(&raw mut cset, sch as ::core::ffi::c_int) == 0 {
                                        break;
                                    }
                                    end = end.offset(1);
                                    width = width.wrapping_sub(1);
                                    if width == 0 as size_t {
                                        break;
                                    }
                                }
                                ReleaseCharSet(&raw mut cset);
                                if string == end {
                                    break;
                                }
                                if flags & SCAN_SUPPRESS == 0 {
                                    if numVars != 0 && objIndex >= argCount {
                                        current_block = 17599097503002835108;
                                    } else {
                                        if numVars != 0 {
                                            let fresh21 = objIndex;
                                            objIndex = objIndex + 1;
                                            current = args.offset(fresh21 as isize);
                                            let mut current_block_159: u64;
                                            let mut _zv_1: *mut zval = current;
                                            if 1 as ::core::ffi::c_int != 0
                                                || (zval_get_type(_zv_1) as ::core::ffi::c_int
                                                    == 10 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                            {
                                                let mut ref_2: *mut zend_reference =
                                                    (*_zv_1).value.ref_0;
                                                if !(*ref_2).sources.ptr.is_null()
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    zend_try_assign_typed_ref_stringl(
                                                        ref_2,
                                                        string,
                                                        end.offset_from(string)
                                                            as ::core::ffi::c_long
                                                            as size_t,
                                                    );
                                                    current_block_159 = 10710847385228534238;
                                                } else {
                                                    _zv_1 = &raw mut (*ref_2).val as *mut zval;
                                                    current_block_159 = 11814324130289762492;
                                                }
                                            } else {
                                                current_block_159 = 11814324130289762492;
                                            }
                                            match current_block_159 {
                                                11814324130289762492 => {
                                                    zval_ptr_safe_dtor(_zv_1 as *mut zval);
                                                    let mut __z_2: *mut zval = _zv_1;
                                                    let mut __s_0: *mut zend_string =
                                                        zend_string_init(
                                                            string,
                                                            end.offset_from(string)
                                                                as ::core::ffi::c_long
                                                                as size_t,
                                                            0 as ::core::ffi::c_int != 0,
                                                        )
                                                            as *mut zend_string;
                                                    (*__z_2).value.str_0 =
                                                        __s_0 as *mut zend_string;
                                                    (*__z_2).u1.type_info =
                                                        IS_STRING_EX as uint32_t;
                                                }
                                                _ => {}
                                            }
                                        } else {
                                            let fresh22 = objIndex;
                                            objIndex = objIndex + 1;
                                            add_index_stringl(
                                                return_value,
                                                fresh22 as zend_ulong,
                                                string,
                                                end.offset_from(string) as ::core::ffi::c_long
                                                    as size_t,
                                            );
                                        }
                                        current_block = 7147782476509834402;
                                    }
                                } else {
                                    current_block = 7147782476509834402;
                                }
                                match current_block {
                                    17599097503002835108 => {}
                                    _ => {
                                        string = end;
                                    }
                                }
                            }
                            105 => {
                                buf[0 as ::core::ffi::c_int as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                                if width == 0 as size_t
                                    || width
                                        > (::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                {
                                    width = (::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        as size_t;
                                }
                                flags |= SCAN_SIGNOK | SCAN_NODIGITS | SCAN_NOZERO;
                                end = &raw mut buf as *mut ::core::ffi::c_char;
                                while width > 0 as size_t {
                                    match *string as ::core::ffi::c_int {
                                        48 => {
                                            if base == 16 as ::core::ffi::c_int {
                                                flags |= SCAN_XOK;
                                            }
                                            if base == 0 as ::core::ffi::c_int {
                                                base = 8 as ::core::ffi::c_int;
                                                flags |= SCAN_XOK;
                                            }
                                            if flags & SCAN_NOZERO != 0 {
                                                flags &=
                                                    !(SCAN_SIGNOK | SCAN_NODIGITS | SCAN_NOZERO);
                                            } else {
                                                flags &= !(SCAN_SIGNOK | SCAN_XOK | SCAN_NODIGITS);
                                            }
                                            current_block = 8552568504716360457;
                                        }
                                        49 | 50 | 51 | 52 | 53 | 54 | 55 => {
                                            if base == 0 as ::core::ffi::c_int {
                                                base = 10 as ::core::ffi::c_int;
                                            }
                                            flags &= !(SCAN_SIGNOK | SCAN_XOK | SCAN_NODIGITS);
                                            current_block = 8552568504716360457;
                                        }
                                        56 | 57 => {
                                            if base == 0 as ::core::ffi::c_int {
                                                base = 10 as ::core::ffi::c_int;
                                            }
                                            if base <= 8 as ::core::ffi::c_int {
                                                current_block = 15115612870595956036;
                                            } else {
                                                flags &= !(SCAN_SIGNOK | SCAN_XOK | SCAN_NODIGITS);
                                                current_block = 8552568504716360457;
                                            }
                                        }
                                        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101
                                        | 102 => {
                                            if base <= 10 as ::core::ffi::c_int {
                                                current_block = 15115612870595956036;
                                            } else {
                                                flags &= !(SCAN_SIGNOK | SCAN_XOK | SCAN_NODIGITS);
                                                current_block = 8552568504716360457;
                                            }
                                        }
                                        43 | 45 => {
                                            if flags & SCAN_SIGNOK != 0 {
                                                flags &= !SCAN_SIGNOK;
                                                current_block = 8552568504716360457;
                                            } else {
                                                current_block = 15115612870595956036;
                                            }
                                        }
                                        120 | 88 => {
                                            if flags & SCAN_XOK != 0
                                                && end
                                                    == (&raw mut buf as *mut ::core::ffi::c_char)
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                            {
                                                base = 16 as ::core::ffi::c_int;
                                                flags &= !SCAN_XOK;
                                                current_block = 8552568504716360457;
                                            } else {
                                                current_block = 15115612870595956036;
                                            }
                                        }
                                        _ => {
                                            current_block = 15115612870595956036;
                                        }
                                    }
                                    match current_block {
                                        15115612870595956036 => {
                                            break;
                                        }
                                        _ => {
                                            let fresh23 = string;
                                            string = string.offset(1);
                                            let fresh24 = end;
                                            end = end.offset(1);
                                            *fresh24 = *fresh23;
                                            if *string as ::core::ffi::c_int == '\0' as i32 {
                                                break;
                                            }
                                            width = width.wrapping_sub(1);
                                        }
                                    }
                                }
                                if flags & SCAN_NODIGITS != 0 {
                                    if *string as ::core::ffi::c_int == '\0' as i32 {
                                        underflow = 1 as ::core::ffi::c_int;
                                    }
                                    break;
                                } else {
                                    if *end.offset(-(1 as ::core::ffi::c_int) as isize)
                                        as ::core::ffi::c_int
                                        == 'x' as i32
                                        || *end.offset(-(1 as ::core::ffi::c_int) as isize)
                                            as ::core::ffi::c_int
                                            == 'X' as i32
                                    {
                                        end = end.offset(-1);
                                        string = string.offset(-1);
                                    }
                                    if flags & SCAN_SUPPRESS == 0 {
                                        *end = '\0' as i32 as ::core::ffi::c_char;
                                        value = Some(fn_0.expect("non-null function pointer"))
                                            .expect("non-null function pointer")(
                                            &raw mut buf as *mut ::core::ffi::c_char,
                                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                            base,
                                        );
                                        if flags & SCAN_UNSIGNED != 0 && value < 0 as zend_long {
                                            ap_php_snprintf(
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                                    as size_t,
                                                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                                                value,
                                            );
                                            if !(numVars != 0 && objIndex >= argCount) {
                                                if numVars != 0 {
                                                    let fresh25 = objIndex;
                                                    objIndex = objIndex + 1;
                                                    current = args.offset(fresh25 as isize);
                                                    let mut current_block_221: u64;
                                                    let mut _zv_2: *mut zval = current;
                                                    if 1 as ::core::ffi::c_int != 0
                                                        || (zval_get_type(_zv_2)
                                                            as ::core::ffi::c_int
                                                            == 10 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                    {
                                                        let mut ref_3: *mut zend_reference =
                                                            (*_zv_2).value.ref_0;
                                                        if !(*ref_3).sources.ptr.is_null()
                                                            as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            zend_try_assign_typed_ref_string(
                                                                ref_3,
                                                                &raw mut buf
                                                                    as *mut ::core::ffi::c_char,
                                                            );
                                                            current_block_221 = 127256532292687007;
                                                        } else {
                                                            _zv_2 =
                                                                &raw mut (*ref_3).val as *mut zval;
                                                            current_block_221 =
                                                                18330534242458572360;
                                                        }
                                                    } else {
                                                        current_block_221 = 18330534242458572360;
                                                    }
                                                    match current_block_221 {
                                                        18330534242458572360 => {
                                                            zval_ptr_safe_dtor(_zv_2 as *mut zval);
                                                            let mut _s: *const ::core::ffi::c_char =
                                                                &raw mut buf
                                                                    as *mut ::core::ffi::c_char;
                                                            let mut __z_3: *mut zval = _zv_2;
                                                            let mut __s_1: *mut zend_string =
                                                                zend_string_init(
                                                                    _s,
                                                                    strlen(_s),
                                                                    0 as ::core::ffi::c_int != 0,
                                                                )
                                                                    as *mut zend_string;
                                                            (*__z_3).value.str_0 =
                                                                __s_1 as *mut zend_string;
                                                            (*__z_3).u1.type_info =
                                                                IS_STRING_EX as uint32_t;
                                                        }
                                                        _ => {}
                                                    }
                                                } else {
                                                    let fresh26 = objIndex;
                                                    objIndex = objIndex + 1;
                                                    add_index_string(
                                                        return_value,
                                                        fresh26 as zend_ulong,
                                                        &raw mut buf as *mut ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                        } else if !(numVars != 0 && objIndex >= argCount) {
                                            if numVars != 0 {
                                                let fresh27 = objIndex;
                                                objIndex = objIndex + 1;
                                                current = args.offset(fresh27 as isize);
                                                let mut current_block_237: u64;
                                                let mut _zv_3: *mut zval = current;
                                                if 1 as ::core::ffi::c_int != 0
                                                    || (zval_get_type(_zv_3) as ::core::ffi::c_int
                                                        == 10 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                {
                                                    let mut ref_4: *mut zend_reference =
                                                        (*_zv_3).value.ref_0;
                                                    if !(*ref_4).sources.ptr.is_null()
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        zend_try_assign_typed_ref_long(
                                                            ref_4, value,
                                                        );
                                                        current_block_237 = 1435546461801644322;
                                                    } else {
                                                        _zv_3 = &raw mut (*ref_4).val as *mut zval;
                                                        current_block_237 = 2595745308905254098;
                                                    }
                                                } else {
                                                    current_block_237 = 2595745308905254098;
                                                }
                                                match current_block_237 {
                                                    2595745308905254098 => {
                                                        zval_ptr_safe_dtor(_zv_3 as *mut zval);
                                                        let mut __z_4: *mut zval = _zv_3;
                                                        (*__z_4).value.lval = value;
                                                        (*__z_4).u1.type_info = IS_LONG as uint32_t;
                                                    }
                                                    _ => {}
                                                }
                                            } else {
                                                let fresh28 = objIndex;
                                                objIndex = objIndex + 1;
                                                add_index_long(
                                                    return_value,
                                                    fresh28 as zend_ulong,
                                                    value,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            102 => {
                                buf[0 as ::core::ffi::c_int as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                                if width == 0 as size_t
                                    || width
                                        > (::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                {
                                    width = (::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        as size_t;
                                }
                                flags |= SCAN_SIGNOK | SCAN_NODIGITS | SCAN_PTOK | SCAN_EXPOK;
                                end = &raw mut buf as *mut ::core::ffi::c_char;
                                while width > 0 as size_t {
                                    match *string as ::core::ffi::c_int {
                                        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                                            flags &= !(SCAN_SIGNOK | SCAN_NODIGITS);
                                            current_block = 2491802696365710208;
                                        }
                                        43 | 45 => {
                                            if flags & SCAN_SIGNOK != 0 {
                                                flags &= !SCAN_SIGNOK;
                                                current_block = 2491802696365710208;
                                            } else {
                                                current_block = 13878384739916089420;
                                            }
                                        }
                                        46 => {
                                            if flags & SCAN_PTOK != 0 {
                                                flags &= !(SCAN_SIGNOK | SCAN_PTOK);
                                                current_block = 2491802696365710208;
                                            } else {
                                                current_block = 13878384739916089420;
                                            }
                                        }
                                        101 | 69 => {
                                            if flags & (SCAN_NODIGITS | SCAN_EXPOK) == SCAN_EXPOK {
                                                flags = flags & !(SCAN_EXPOK | SCAN_PTOK)
                                                    | SCAN_SIGNOK
                                                    | SCAN_NODIGITS;
                                                current_block = 2491802696365710208;
                                            } else {
                                                current_block = 13878384739916089420;
                                            }
                                        }
                                        _ => {
                                            current_block = 13878384739916089420;
                                        }
                                    }
                                    match current_block {
                                        13878384739916089420 => {
                                            break;
                                        }
                                        _ => {
                                            let fresh29 = string;
                                            string = string.offset(1);
                                            let fresh30 = end;
                                            end = end.offset(1);
                                            *fresh30 = *fresh29;
                                            if *string as ::core::ffi::c_int == '\0' as i32 {
                                                break;
                                            }
                                            width = width.wrapping_sub(1);
                                        }
                                    }
                                }
                                if flags & SCAN_NODIGITS != 0 {
                                    if flags & SCAN_EXPOK != 0 {
                                        if *string as ::core::ffi::c_int == '\0' as i32 {
                                            underflow = 1 as ::core::ffi::c_int;
                                        }
                                        break;
                                    } else {
                                        end = end.offset(-1);
                                        string = string.offset(-1);
                                        if *end as ::core::ffi::c_int != 'e' as i32
                                            && *end as ::core::ffi::c_int != 'E' as i32
                                        {
                                            end = end.offset(-1);
                                            string = string.offset(-1);
                                        }
                                    }
                                }
                                if flags & SCAN_SUPPRESS == 0 {
                                    let mut dvalue: ::core::ffi::c_double = 0.;
                                    *end = '\0' as i32 as ::core::ffi::c_char;
                                    dvalue = zend_strtod(
                                        &raw mut buf as *mut ::core::ffi::c_char,
                                        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                                    );
                                    if !(numVars != 0 && objIndex >= argCount) {
                                        if numVars != 0 {
                                            let fresh31 = objIndex;
                                            objIndex = objIndex + 1;
                                            current = args.offset(fresh31 as isize);
                                            let mut current_block_275: u64;
                                            let mut _zv_4: *mut zval = current;
                                            if 1 as ::core::ffi::c_int != 0
                                                || (zval_get_type(_zv_4) as ::core::ffi::c_int
                                                    == 10 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                            {
                                                let mut ref_5: *mut zend_reference =
                                                    (*_zv_4).value.ref_0;
                                                if !(*ref_5).sources.ptr.is_null()
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    zend_try_assign_typed_ref_double(ref_5, dvalue);
                                                    current_block_275 = 3114942136873673699;
                                                } else {
                                                    _zv_4 = &raw mut (*ref_5).val as *mut zval;
                                                    current_block_275 = 3833533383168497677;
                                                }
                                            } else {
                                                current_block_275 = 3833533383168497677;
                                            }
                                            match current_block_275 {
                                                3833533383168497677 => {
                                                    zval_ptr_safe_dtor(_zv_4 as *mut zval);
                                                    let mut __z_5: *mut zval = _zv_4;
                                                    (*__z_5).value.dval = dvalue;
                                                    (*__z_5).u1.type_info = IS_DOUBLE as uint32_t;
                                                }
                                                _ => {}
                                            }
                                        } else {
                                            let fresh32 = objIndex;
                                            objIndex = objIndex + 1;
                                            add_index_double(
                                                return_value,
                                                fresh32 as zend_ulong,
                                                dvalue,
                                            );
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                        nconversions += 1;
                        continue;
                    }
                }
            }
            if *string as ::core::ffi::c_int == '\0' as i32 {
                underflow = 1 as ::core::ffi::c_int;
                break;
            } else {
                sch = *string;
                string = string.offset(1);
                if *ch as ::core::ffi::c_int != sch as ::core::ffi::c_int {
                    break;
                }
            }
        }
    }
    result = SUCCESS as ::core::ffi::c_int;
    if underflow != 0 && 0 as ::core::ffi::c_int == nconversions {
        scan_set_error_return(numVars, return_value);
        result = SCAN_ERROR_EOF;
    } else if numVars != 0 {
        zval_ptr_dtor(return_value as *mut zval);
        let mut __z_6: *mut zval = return_value;
        (*__z_6).value.lval = nconversions as zend_long;
        (*__z_6).u1.type_info = IS_LONG as uint32_t;
    } else {
        nconversions < totalVars;
    }
    return result;
}
#[inline]
unsafe extern "C" fn scan_set_error_return(
    mut numVars: ::core::ffi::c_int,
    mut return_value: *mut zval,
) {
    if numVars != 0 {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        convert_to_null(return_value as *mut zval);
    };
}
pub const SCAN_MAX_ARGS: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const SCAN_ERROR_EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SCAN_ERROR_INVALID_FORMAT: ::core::ffi::c_int = SCAN_ERROR_EOF - 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
