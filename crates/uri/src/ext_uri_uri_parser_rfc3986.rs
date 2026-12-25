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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

extern "C" {
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _fecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_handle_delayed_oom();
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    static mut php_uri_ce_error: *mut zend_class_entry;
    static mut php_uri_ce_invalid_uri_exception: *mut zend_class_entry;
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriParseSingleUriExMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        errorPos: *mut *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriMembersMmA(uri: *mut UriUriA, memory: *mut UriMemoryManager)
        -> ::core::ffi::c_int;
    fn uriAddBaseUriExMmA(
        absoluteDest: *mut UriUriA,
        relativeSource: *const UriUriA,
        absoluteBase: *const UriUriA,
        options: UriResolutionOptions,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriToStringCharsRequiredA(
        uri: *const UriUriA,
        charsRequired: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn uriToStringA(
        dest: *mut ::core::ffi::c_char,
        uri: *const UriUriA,
        maxChars: ::core::ffi::c_int,
        charsWritten: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn uriCopyUriMmA(
        destUri: *mut UriUriA,
        sourceUri: *const UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriNormalizeSyntaxExMmA(
        uri: *mut UriUriA,
        mask: ::core::ffi::c_uint,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriMakeOwnerMmA(uri: *mut UriUriA, memory: *mut UriMemoryManager) -> ::core::ffi::c_int;
    fn uriSetFragmentMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetHostAutoMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetPathMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetPortTextMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetQueryMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetSchemeMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriSetUserInfoMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_parser {
    pub name: *const ::core::ffi::c_char,
    pub parse: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
            *const ::core::ffi::c_void,
            *mut zval,
            bool,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub clone: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub scheme: php_uri_property_handler,
    pub username: php_uri_property_handler,
    pub password: php_uri_property_handler,
    pub host: php_uri_property_handler,
    pub port: php_uri_property_handler,
    pub path: php_uri_property_handler,
    pub query: php_uri_property_handler,
    pub fragment: php_uri_property_handler,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_property_handler {
    pub read: php_uri_property_handler_read,
    pub write: php_uri_property_handler_write,
}
pub type php_uri_property_handler_write =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result>;
pub type php_uri_property_handler_read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        php_uri_component_read_mode,
        *mut zval,
    ) -> zend_result,
>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
pub type UriMemoryManager = UriMemoryManagerStruct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriMemoryManagerStruct {
    pub malloc: UriFuncMalloc,
    pub calloc: UriFuncCalloc,
    pub realloc: UriFuncRealloc,
    pub reallocarray: UriFuncReallocarray,
    pub free: UriFuncFree,
    pub userData: *mut ::core::ffi::c_void,
}
pub type UriFuncFree =
    Option<unsafe extern "C" fn(*mut UriMemoryManagerStruct, *mut ::core::ffi::c_void) -> ()>;
pub type UriFuncReallocarray = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncRealloc = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncCalloc = Option<
    unsafe extern "C" fn(*mut UriMemoryManagerStruct, size_t, size_t) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncMalloc =
    Option<unsafe extern "C" fn(*mut UriMemoryManagerStruct, size_t) -> *mut ::core::ffi::c_void>;
pub type UriUriA = UriUriStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriUriStructA {
    pub scheme: UriTextRangeA,
    pub userInfo: UriTextRangeA,
    pub hostText: UriTextRangeA,
    pub hostData: UriHostDataA,
    pub portText: UriTextRangeA,
    pub pathHead: *mut UriPathSegmentA,
    pub pathTail: *mut UriPathSegmentA,
    pub query: UriTextRangeA,
    pub fragment: UriTextRangeA,
    pub absolutePath: UriBool,
    pub owner: UriBool,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriBool = ::core::ffi::c_int;
pub type UriTextRangeA = UriTextRangeStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriTextRangeStructA {
    pub first: *const ::core::ffi::c_char,
    pub afterLast: *const ::core::ffi::c_char,
}
pub type UriPathSegmentA = UriPathSegmentStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriPathSegmentStructA {
    pub text: UriTextRangeA,
    pub next: *mut UriPathSegmentStructA,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriHostDataA = UriHostDataStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriHostDataStructA {
    pub ip4: *mut UriIp4,
    pub ip6: *mut UriIp6,
    pub ipFuture: UriTextRangeA,
}
pub type UriIp6 = UriIp6Struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp6Struct {
    pub data: [::core::ffi::c_uchar; 16],
}
pub type UriIp4 = UriIp4Struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp4Struct {
    pub data: [::core::ffi::c_uchar; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_parser_rfc3986_uris {
    pub uri: UriUriA,
    pub normalized_uri: UriUriA,
    pub normalized_uri_initialized: bool,
}
pub type UriResolutionOptions = UriResolutionOptionsEnum;
pub type UriResolutionOptionsEnum = ::core::ffi::c_uint;
pub const URI_RESOLVE_IDENTICAL_SCHEME_COMPAT: UriResolutionOptionsEnum = 1;
pub const URI_RESOLVE_STRICTLY: UriResolutionOptionsEnum = 0;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const MAX_LENGTH_OF_LONG: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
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
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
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
            as ::core::ffi::c_long
            != 0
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
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        };
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const PHP_URI_PARSER_RFC3986: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"Uri\\Rfc3986\\Uri\0")
};
unsafe extern "C" fn php_uri_parser_rfc3986_memory_manager_malloc(
    mut memory_manager: *mut UriMemoryManager,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _femalloc(size)
    } else if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_memory_manager_calloc(
    mut memory_manager: *mut UriMemoryManager,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _fecalloc(nmemb, size)
    } else {
        _ecalloc(nmemb, size)
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_memory_manager_realloc(
    mut memory_manager: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _safe_ferealloc(ptr, 1 as size_t, size, 0 as size_t)
    } else {
        _safe_erealloc(ptr, 1 as size_t, size, 0 as size_t)
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_memory_manager_reallocarray(
    mut memory_manager: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _safe_ferealloc(ptr, nmemb, size, 0 as size_t)
    } else {
        _safe_erealloc(ptr, nmemb, size, 0 as size_t)
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_memory_manager_destroy(
    mut memory_manager: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
) {
    _efree(ptr);
}
static mut php_uri_parser_rfc3986_memory_manager: UriMemoryManager = unsafe {
    UriMemoryManagerStruct {
        malloc: Some(
            php_uri_parser_rfc3986_memory_manager_malloc
                as unsafe extern "C" fn(*mut UriMemoryManager, size_t) -> *mut ::core::ffi::c_void,
        ),
        calloc: Some(
            php_uri_parser_rfc3986_memory_manager_calloc
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    size_t,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        realloc: Some(
            php_uri_parser_rfc3986_memory_manager_realloc
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        reallocarray: Some(
            php_uri_parser_rfc3986_memory_manager_reallocarray
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        free: Some(
            php_uri_parser_rfc3986_memory_manager_destroy
                as unsafe extern "C" fn(*mut UriMemoryManager, *mut ::core::ffi::c_void) -> (),
        ),
        userData: NULL_0,
    }
};
static mut mm: *mut UriMemoryManager =
    unsafe { &raw const php_uri_parser_rfc3986_memory_manager as *mut UriMemoryManager };
unsafe extern "C" fn handle_pending_oom() -> bool {
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_handle_delayed_oom();
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn get_text_range_length(mut range: *const UriTextRangeA) -> size_t {
    return (*range).afterLast.offset_from((*range).first) as ::core::ffi::c_long as size_t;
}
#[inline]
unsafe extern "C" fn has_text_range(mut range: *const UriTextRangeA) -> bool {
    return php_zend_type_core::ptr_is_present((*range).first.is_null()) && php_zend_type_core::ptr_is_present((*range).afterLast.is_null());
}
unsafe extern "C" fn copy_uri(
    mut new_uriparser_uri: *mut UriUriA,
    mut uriparser_uri: *const UriUriA,
) -> bool {
    let mut result: ::core::ffi::c_int = uriCopyUriMmA(new_uriparser_uri, uriparser_uri, mm);
    return result == URI_SUCCESS;
}
unsafe extern "C" fn get_normalized_uri(
    mut uriparser_uris: *mut php_uri_parser_rfc3986_uris,
) -> *mut UriUriA {
    if !(*uriparser_uris).normalized_uri_initialized {
        if !copy_uri(
            &raw mut (*uriparser_uris).normalized_uri,
            &raw mut (*uriparser_uris).uri,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return ::core::ptr::null_mut::<UriUriA>();
        }
        let mut result: ::core::ffi::c_int = uriNormalizeSyntaxExMmA(
            &raw mut (*uriparser_uris).normalized_uri,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            mm,
        );
        if (result != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            uriFreeUriMembersMmA(&raw mut (*uriparser_uris).normalized_uri, mm);
            memset(
                &raw mut (*uriparser_uris).normalized_uri as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<UriUriA>() as size_t,
            );
            return ::core::ptr::null_mut::<UriUriA>();
        }
        (*uriparser_uris).normalized_uri_initialized = true_0 != 0;
    }
    return &raw mut (*uriparser_uris).normalized_uri;
}
unsafe extern "C" fn get_uri_for_reading(
    mut uriparser_uris: *mut php_uri_parser_rfc3986_uris,
    mut read_mode: php_uri_component_read_mode,
) -> *mut UriUriA {
    match read_mode as ::core::ffi::c_uint {
        0 => return &raw mut (*uriparser_uris).uri,
        1 | 2 => return get_normalized_uri(uriparser_uris),
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn get_uri_for_writing(
    mut uriparser_uris: *mut php_uri_parser_rfc3986_uris,
) -> *mut UriUriA {
    return &raw mut (*uriparser_uris).uri;
}
unsafe extern "C" fn php_uri_parser_rfc3986_scheme_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).scheme) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*uriparser_uri).scheme.first,
            get_text_range_length(&raw const (*uriparser_uri).scheme),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_scheme_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetSchemeMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetSchemeMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified scheme is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the scheme\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_uri_parser_rfc3986_userinfo_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).userInfo) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*uriparser_uri).userInfo.first,
            get_text_range_length(&raw const (*uriparser_uri).userInfo),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_uri_parser_rfc3986_userinfo_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetUserInfoMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetUserInfoMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SETUSERINFO_HOST_NOT_SET => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"Cannot set a userinfo without having a host\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified userinfo is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the userinfo\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_username_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).userInfo) {
        let mut length: size_t = get_text_range_length(&raw const (*uriparser_uri).userInfo);
        let mut c: *const ::core::ffi::c_char = memchr(
            (*uriparser_uri).userInfo.first as *const ::core::ffi::c_void,
            ':' as i32,
            length,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(c.is_null()) && php_zend_type_core::value_is_positive(length) {
            let mut __z: *mut zval = retval;
            let mut __s: *mut zend_string = zend_string_init(
                (*uriparser_uri).userInfo.first,
                length,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else if php_zend_type_core::ptr_is_present(c.is_null())
            && c.offset_from((*uriparser_uri).userInfo.first) as ::core::ffi::c_long
                > 0 as ::core::ffi::c_long
        {
            let mut __z_0: *mut zval = retval;
            let mut __s_0: *mut zend_string = zend_string_init(
                (*uriparser_uri).userInfo.first,
                c.offset_from((*uriparser_uri).userInfo.first) as ::core::ffi::c_long as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_1: *mut zval = retval;
            let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_password_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).userInfo) {
        let mut c: *const ::core::ffi::c_char = memchr(
            (*uriparser_uri).userInfo.first as *const ::core::ffi::c_void,
            ':' as i32,
            get_text_range_length(&raw const (*uriparser_uri).userInfo),
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(c.is_null())
            && (*uriparser_uri).userInfo.afterLast.offset_from(c) as ::core::ffi::c_long
                - 1 as ::core::ffi::c_long
                > 0 as ::core::ffi::c_long
        {
            let mut __z: *mut zval = retval;
            let mut __s: *mut zend_string = zend_string_init(
                c.offset(1 as ::core::ffi::c_int as isize),
                ((*uriparser_uri).userInfo.afterLast.offset_from(c) as ::core::ffi::c_long
                    - 1 as ::core::ffi::c_long) as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_0: *mut zval = retval;
            let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_host_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).hostText) {
        if php_zend_type_core::ptr_is_present((*uriparser_uri).hostData.ip6.is_null())
            || php_zend_type_core::ptr_is_present((*uriparser_uri).hostData.ipFuture.first.is_null())
        {
            let mut host_str: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            smart_str_appendc(&raw mut host_str, '[' as i32 as ::core::ffi::c_char);
            smart_str_appendl(
                &raw mut host_str,
                (*uriparser_uri).hostText.first,
                get_text_range_length(&raw const (*uriparser_uri).hostText),
            );
            smart_str_appendc(&raw mut host_str, ']' as i32 as ::core::ffi::c_char);
            let mut __z: *mut zval = retval;
            let mut __s: *mut zend_string = smart_str_extract(&raw mut host_str);
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_0: *mut zval = retval;
            let mut __s_0: *mut zend_string = zend_string_init(
                (*uriparser_uri).hostText.first,
                get_text_range_length(&raw const (*uriparser_uri).hostText),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_host_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetHostAutoMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetHostAutoMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SETHOST_PORT_SET => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"Cannot remove the host from a URI that has a port\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        URI_ERROR_SETHOST_USERINFO_SET => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"Cannot remove the host from a URI that has a userinfo\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified host is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the host\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn port_str_to_zend_long_checked(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_long {
    while len > 1 as size_t && *str as ::core::ffi::c_int == '0' as i32 {
        str = str.offset(1);
        len = len.wrapping_sub(1);
    }
    if len > MAX_LENGTH_OF_LONG as size_t {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    *(zend_mempcpy(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    ) as *mut ::core::ffi::c_char) = 0 as ::core::ffi::c_char;
    let mut result: zend_ulong = strtoull(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as zend_ulong;
    if result > ZEND_LONG_MAX as zend_ulong {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    return result as zend_long;
}
unsafe extern "C" fn php_uri_parser_rfc3986_port_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(has_text_range(&raw const (*uriparser_uri).portText) as ::core::ffi::c_int)
        && get_text_range_length(&raw const (*uriparser_uri).portText) > 0 as size_t
    {
        let mut __z: *mut zval = retval;
        (*__z).value.lval = port_str_to_zend_long_checked(
            (*uriparser_uri).portText.first,
            get_text_range_length(&raw const (*uriparser_uri).portText),
        );
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_port_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetPortTextMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        let mut tmp: *mut zend_string = zend_long_to_str((*value).value.lval);
        result = uriSetPortTextMmA(
            uriparser_uri,
            &raw mut (*tmp).val as *mut ::core::ffi::c_char,
            (&raw mut (*tmp).val as *mut ::core::ffi::c_char).offset((*tmp).len as isize),
            mm,
        );
        zend_string_release_ex(tmp as *mut zend_string, false_0 != 0);
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SETPORT_HOST_NOT_SET => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"Cannot set a port without having a host\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified port is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the port\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_path_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*uriparser_uri).pathHead.is_null()) {
        let mut str: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        if php_zend_type_core::value_is_nonzero((*uriparser_uri).absolutePath) || uriHasHostA(uriparser_uri) != 0 {
            smart_str_appendc(&raw mut str, '/' as i32 as ::core::ffi::c_char);
        }
        let mut p: *const UriPathSegmentA = (*uriparser_uri).pathHead;
        while php_zend_type_core::ptr_is_present(p.is_null()) {
            smart_str_appendl(
                &raw mut str,
                (*p).text.first,
                get_text_range_length(&raw const (*p).text),
            );
            if php_zend_type_core::ptr_is_present((*p).next.is_null()) {
                smart_str_appendc(&raw mut str, '/' as i32 as ::core::ffi::c_char);
            }
            p = (*p).next;
        }
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut str);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else if php_zend_type_core::value_is_nonzero((*uriparser_uri).absolutePath) {
        let mut _c: ::core::ffi::c_char = '/' as i32 as ::core::ffi::c_char;
        let mut __z_0: *mut zval = retval;
        let mut __s_0: *mut zend_string = zend_one_char_string[_c as zend_uchar as usize];
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        let mut __z_1: *mut zval = retval;
        let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_path_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if (*(*value).value.str_0).len == 0 as size_t {
        result = uriSetPathMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetPathMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified path is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the path\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_query_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).query) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*uriparser_uri).query.first,
            get_text_range_length(&raw const (*uriparser_uri).query),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_query_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetQueryMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetQueryMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified query is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the query\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn php_uri_parser_rfc3986_fragment_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *const UriUriA =
        get_uri_for_reading(uri as *mut php_uri_parser_rfc3986_uris, read_mode);
    if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    if has_text_range(&raw const (*uriparser_uri).fragment) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*uriparser_uri).fragment.first,
            get_text_range_length(&raw const (*uriparser_uri).fragment),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_rfc3986_fragment_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut uriparser_uri: *mut UriUriA =
        get_uri_for_writing(uri as *mut php_uri_parser_rfc3986_uris);
    let mut result: ::core::ffi::c_int = 0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_NULL {
        result = uriSetFragmentMmA(
            uriparser_uri,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            mm,
        );
    } else {
        result = uriSetFragmentMmA(
            uriparser_uri,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                .offset((*(*value).value.str_0).len as isize),
            mm,
        );
    }
    match result {
        URI_SUCCESS => return SUCCESS,
        URI_ERROR_SYNTAX => {
            zend_throw_exception(
                php_uri_ce_invalid_uri_exception,
                b"The specified fragment is malformed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
        _ => {
            if handle_pending_oom() {
                return FAILURE;
            }
            zend_throw_exception(
                php_uri_ce_error,
                b"Failed to update the fragment\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return FAILURE;
        }
    };
}
unsafe extern "C" fn uriparser_create_uris() -> *mut php_uri_parser_rfc3986_uris {
    let mut uriparser_uris: *mut php_uri_parser_rfc3986_uris = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_uri_parser_rfc3986_uris>() as size_t,
    )
        as *mut php_uri_parser_rfc3986_uris;
    (*uriparser_uris).normalized_uri_initialized = false_0 != 0;
    return uriparser_uris;
}
#[no_mangle]
pub unsafe extern "C" fn php_uri_parser_rfc3986_parse_ex(
    mut uri_str: *const ::core::ffi::c_char,
    mut uri_str_len: size_t,
    mut uriparser_base_urls: *const php_uri_parser_rfc3986_uris,
    mut silent: bool,
) -> *mut php_uri_parser_rfc3986_uris {
    let mut uriparser_uris: *mut php_uri_parser_rfc3986_uris =
        ::core::ptr::null_mut::<php_uri_parser_rfc3986_uris>();
    let mut current_block: u64;
    let mut uri: UriUriA = UriUriStructA {
        scheme: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        userInfo: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        hostText: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        hostData: UriHostDataStructA {
            ip4: ::core::ptr::null_mut::<UriIp4>(),
            ip6: ::core::ptr::null_mut::<UriIp6>(),
            ipFuture: UriTextRangeStructA {
                first: ::core::ptr::null::<::core::ffi::c_char>(),
                afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
            },
        },
        portText: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        pathHead: ::core::ptr::null_mut::<UriPathSegmentA>(),
        pathTail: ::core::ptr::null_mut::<UriPathSegmentA>(),
        query: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        fragment: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        absolutePath: 0,
        owner: 0,
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut result: ::core::ffi::c_int = uriParseSingleUriExMmA(
        &raw mut uri,
        uri_str,
        uri_str.offset(uri_str_len as isize),
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        mm,
    );
    if result != URI_SUCCESS {
        if !handle_pending_oom() && !silent {
            match result {
                URI_ERROR_SYNTAX => {
                    zend_throw_exception(
                        php_uri_ce_invalid_uri_exception,
                        b"The specified URI is malformed\0" as *const u8
                            as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                }
                _ => {
                    zend_throw_exception(
                        php_uri_ce_error,
                        b"Failed to parse the specified URI\0" as *const u8
                            as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                }
            }
        }
    } else {
        if php_zend_type_core::ptr_is_present(uriparser_base_urls.is_null()) {
            let mut tmp: UriUriA = UriUriStructA {
                scheme: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                userInfo: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                hostText: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                hostData: UriHostDataStructA {
                    ip4: ::core::ptr::null_mut::<UriIp4>(),
                    ip6: ::core::ptr::null_mut::<UriIp6>(),
                    ipFuture: UriTextRangeStructA {
                        first: ::core::ptr::null::<::core::ffi::c_char>(),
                        afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                    },
                },
                portText: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                pathHead: ::core::ptr::null_mut::<UriPathSegmentA>(),
                pathTail: ::core::ptr::null_mut::<UriPathSegmentA>(),
                query: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                fragment: UriTextRangeStructA {
                    first: ::core::ptr::null::<::core::ffi::c_char>(),
                    afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
                },
                absolutePath: 0,
                owner: 0,
                reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            let mut result_0: ::core::ffi::c_int = uriAddBaseUriExMmA(
                &raw mut tmp,
                &raw mut uri,
                &raw const (*uriparser_base_urls).uri,
                URI_RESOLVE_STRICTLY,
                mm,
            );
            if result_0 != URI_SUCCESS {
                if !handle_pending_oom() && !silent {
                    match result_0 {
                        URI_ERROR_ADDBASE_REL_BASE => {
                            zend_throw_exception(
                                php_uri_ce_invalid_uri_exception,
                                b"The specified base URI must be absolute\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                0 as zend_long,
                            );
                        }
                        _ => {
                            zend_throw_exception(
                                php_uri_ce_error,
                                b"Failed to resolve the specified URI against the base URI\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                0 as zend_long,
                            );
                        }
                    }
                }
                current_block = 10301803938484398197;
            } else {
                uriFreeUriMembersMmA(&raw mut uri, mm);
                uri = tmp;
                current_block = 5948590327928692120;
            }
        } else {
            current_block = 5948590327928692120;
        }
        match current_block {
            10301803938484398197 => {}
            _ => {
                if (uriMakeOwnerMmA(&raw mut uri, mm) != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if !handle_pending_oom() && !silent {
                        zend_throw_exception(
                            php_uri_ce_error,
                            b"Failed to parse the specified URI\0" as *const u8
                                as *const ::core::ffi::c_char,
                            0 as zend_long,
                        );
                    }
                } else {
                    if php_zend_type_core::value_is_nonzero(has_text_range(&raw mut uri.portText) as ::core::ffi::c_int)
                        && get_text_range_length(&raw mut uri.portText) > 0 as size_t
                    {
                        if port_str_to_zend_long_checked(
                            uri.portText.first,
                            get_text_range_length(&raw mut uri.portText),
                        ) == -(1 as ::core::ffi::c_int) as zend_long
                        {
                            if !silent {
                                zend_throw_exception(
                                    php_uri_ce_invalid_uri_exception,
                                    b"The port is out of range\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    0 as zend_long,
                                );
                            }
                            current_block = 10301803938484398197;
                        } else {
                            current_block = 14763689060501151050;
                        }
                    } else {
                        current_block = 14763689060501151050;
                    }
                    match current_block {
                        10301803938484398197 => {}
                        _ => {
                            uriparser_uris = uriparser_create_uris();
                            (*uriparser_uris).uri = uri;
                            return uriparser_uris;
                        }
                    }
                }
            }
        }
    }
    uriFreeUriMembersMmA(&raw mut uri, mm);
    return ::core::ptr::null_mut::<php_uri_parser_rfc3986_uris>();
}
#[no_mangle]
pub unsafe extern "C" fn php_uri_parser_rfc3986_parse(
    mut uri_str: *const ::core::ffi::c_char,
    mut uri_str_len: size_t,
    mut base_url: *const ::core::ffi::c_void,
    mut errors: *mut zval,
    mut silent: bool,
) -> *mut ::core::ffi::c_void {
    return php_uri_parser_rfc3986_parse_ex(
        uri_str,
        uri_str_len,
        base_url as *const php_uri_parser_rfc3986_uris,
        silent,
    ) as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn php_uri_parser_rfc3986_clone(
    mut uri: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut uriparser_uris: *const php_uri_parser_rfc3986_uris =
        uri as *const php_uri_parser_rfc3986_uris;
    let mut new_uriparser_uris: *mut php_uri_parser_rfc3986_uris = uriparser_create_uris();
    if !copy_uri(
        &raw mut (*new_uriparser_uris).uri,
        &raw const (*uriparser_uris).uri,
    ) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        _efree(new_uriparser_uris as *mut ::core::ffi::c_void);
        return NULL_0;
    }
    return new_uriparser_uris as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn php_uri_parser_rfc3986_to_string(
    mut uri: *mut ::core::ffi::c_void,
    mut recomposition_mode: php_uri_recomposition_mode,
    mut exclude_fragment: bool,
) -> *mut zend_string {
    let mut output_length: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut allocation_size: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut uri_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut uriparser_uris: *mut php_uri_parser_rfc3986_uris =
        uri as *mut php_uri_parser_rfc3986_uris;
    let mut uriparser_uri: *const UriUriA = ::core::ptr::null::<UriUriA>();
    if recomposition_mode as ::core::ffi::c_uint
        == PHP_URI_RECOMPOSITION_MODE_RAW_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
        || recomposition_mode as ::core::ffi::c_uint
            == PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        uriparser_uri = &raw mut (*uriparser_uris).uri;
        current_block = 11875828834189669668;
    } else {
        uriparser_uri = get_normalized_uri(uriparser_uris);
        if php_zend_type_core::ptr_is_absent(uriparser_uri.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block = 2425438915763924218;
        } else {
            current_block = 11875828834189669668;
        }
    }
    match current_block {
        11875828834189669668 => {
            output_length = 0 as ::core::ffi::c_int;
            result = uriToStringCharsRequiredA(uriparser_uri, &raw mut output_length);
            if !((result != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if !((output_length == 2147483647 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
                {
                    allocation_size = output_length + 1 as ::core::ffi::c_int;
                    uri_string = zend_string_alloc(output_length as size_t, false_0 != 0)
                        as *mut zend_string;
                    result = uriToStringA(
                        &raw mut (*uri_string).val as *mut ::core::ffi::c_char,
                        uriparser_uri,
                        allocation_size,
                        ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    );
                    if !((result != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0)
                    {
                        if exclude_fragment {
                            let mut pos: *const ::core::ffi::c_char = zend_memrchr(
                                &raw mut (*uri_string).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                '#' as i32,
                                (*uri_string).len,
                            )
                                as *const ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(pos.is_null()) {
                                uri_string = zend_string_truncate(
                                    uri_string as *mut zend_string,
                                    pos.offset_from(
                                        &raw mut (*uri_string).val as *mut ::core::ffi::c_char,
                                    ) as ::core::ffi::c_long
                                        as size_t,
                                    false_0 != 0,
                                ) as *mut zend_string;
                                *(&raw mut (*uri_string).val as *mut ::core::ffi::c_char)
                                    .offset((*uri_string).len as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        }
                        return uri_string;
                    }
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(uri_string.is_null()) {
        zend_string_free(uri_string as *mut zend_string);
        uri_string = ::core::ptr::null_mut::<zend_string>();
    }
    return uri_string;
}
unsafe extern "C" fn php_uri_parser_rfc3986_destroy(mut uri: *mut ::core::ffi::c_void) {
    let mut uriparser_uris: *mut php_uri_parser_rfc3986_uris =
        uri as *mut php_uri_parser_rfc3986_uris;
    if php_zend_type_core::ptr_is_absent(uriparser_uris.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    uriFreeUriMembersMmA(&raw mut (*uriparser_uris).uri, mm);
    uriFreeUriMembersMmA(&raw mut (*uriparser_uris).normalized_uri, mm);
    _efree(uriparser_uris as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub static mut php_uri_parser_rfc3986: php_uri_parser = unsafe {
    php_uri_parser {
        name: PHP_URI_PARSER_RFC3986.as_ptr(),
        parse: Some(
            php_uri_parser_rfc3986_parse
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    *const ::core::ffi::c_void,
                    *mut zval,
                    bool,
                ) -> *mut ::core::ffi::c_void,
        ),
        clone: Some(
            php_uri_parser_rfc3986_clone
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        ),
        to_string: Some(
            php_uri_parser_rfc3986_to_string
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    php_uri_recomposition_mode,
                    bool,
                ) -> *mut zend_string,
        ),
        destroy: Some(
            php_uri_parser_rfc3986_destroy as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        property_handler: C2RustUnnamed_15 {
            scheme: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_scheme_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_scheme_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            username: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_username_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: None,
            },
            password: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_password_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: None,
            },
            host: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_host_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_host_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            port: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_port_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_port_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            path: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_path_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_path_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            query: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_query_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_query_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            fragment: php_uri_property_handler {
                read: Some(
                    php_uri_parser_rfc3986_fragment_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_rfc3986_fragment_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
        },
    }
};
pub const URI_SUCCESS: ::core::ffi::c_int = 0;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1;
pub const URI_ERROR_ADDBASE_REL_BASE: ::core::ffi::c_int = 5;
pub const URI_ERROR_SETUSERINFO_HOST_NOT_SET: ::core::ffi::c_int = 12;
pub const URI_ERROR_SETPORT_HOST_NOT_SET: ::core::ffi::c_int = 13;
pub const URI_ERROR_SETHOST_USERINFO_SET: ::core::ffi::c_int = 14;
pub const URI_ERROR_SETHOST_PORT_SET: ::core::ffi::c_int = 15;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 7827225483719254306;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 7827225483719254306;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        7827225483719254306 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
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
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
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
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
