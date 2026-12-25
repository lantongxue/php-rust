// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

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
pub struct _zend_encoding {
    _private: [u8; 0],
}

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn stpcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut zend_getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_get_configuration_directive(name: *mut zend_string) -> *mut zval;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn _convert_to_string(op: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut ini_scanner_globals: zend_ini_scanner_globals;
    fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;
    fn zend_get_constant(name: *mut zend_string) -> *mut zval;
    fn zend_ini_scanner_get_lineno() -> ::core::ffi::c_int;
    fn zend_ini_scanner_get_filename() -> *const ::core::ffi::c_char;
    fn zend_ini_open_file_for_scanning(
        fh: *mut zend_file_handle,
        scanner_mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_ini_prepare_string_for_scanning(
        str: *const ::core::ffi::c_char,
        scanner_mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn ini_lex(ini_lval: *mut zval) -> ::core::ffi::c_int;
    fn shutdown_ini_scanner();
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_15,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub struct _zend_ini_scanner_globals {
    pub yy_in: *mut zend_file_handle,
    pub yy_out: *mut zend_file_handle,
    pub yy_leng: ::core::ffi::c_uint,
    pub yy_start: *const ::core::ffi::c_uchar,
    pub yy_text: *const ::core::ffi::c_uchar,
    pub yy_cursor: *const ::core::ffi::c_uchar,
    pub yy_marker: *const ::core::ffi::c_uchar,
    pub yy_limit: *const ::core::ffi::c_uchar,
    pub yy_state: ::core::ffi::c_int,
    pub state_stack: zend_stack,
    pub filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub scanner_mode: ::core::ffi::c_int,
}
pub type zend_ini_scanner_globals = _zend_ini_scanner_globals;
pub type yy_state_t = yytype_int8;
pub type yytype_int8 = ::core::ffi::c_schar;
pub type INI_STYPE = zval;
pub type yysymbol_kind_t = ::core::ffi::c_int;
pub const YYSYMBOL_constant_string: yysymbol_kind_t = 58;
pub const YYSYMBOL_constant_literal: yysymbol_kind_t = 57;
pub const YYSYMBOL_fallback: yysymbol_kind_t = 56;
pub const YYSYMBOL_cfg_var_ref: yysymbol_kind_t = 55;
pub const YYSYMBOL_expr: yysymbol_kind_t = 54;
pub const YYSYMBOL_var_string_list: yysymbol_kind_t = 53;
pub const YYSYMBOL_var_string_list_section: yysymbol_kind_t = 52;
pub const YYSYMBOL_encapsed_list: yysymbol_kind_t = 51;
pub const YYSYMBOL_option_offset: yysymbol_kind_t = 50;
pub const YYSYMBOL_string_or_value: yysymbol_kind_t = 49;
pub const YYSYMBOL_section_string_or_value: yysymbol_kind_t = 48;
pub const YYSYMBOL_statement: yysymbol_kind_t = 47;
pub const YYSYMBOL_statement_list: yysymbol_kind_t = 46;
pub const YYSYMBOL_YYACCEPT: yysymbol_kind_t = 45;
pub const YYSYMBOL_44_: yysymbol_kind_t = 44;
pub const YYSYMBOL_43_: yysymbol_kind_t = 43;
pub const YYSYMBOL_42_: yysymbol_kind_t = 42;
pub const YYSYMBOL_41_: yysymbol_kind_t = 41;
pub const YYSYMBOL_40_: yysymbol_kind_t = 40;
pub const YYSYMBOL_39_: yysymbol_kind_t = 39;
pub const YYSYMBOL_38_: yysymbol_kind_t = 38;
pub const YYSYMBOL_37_: yysymbol_kind_t = 37;
pub const YYSYMBOL_36_: yysymbol_kind_t = 36;
pub const YYSYMBOL_35_: yysymbol_kind_t = 35;
pub const YYSYMBOL_34_: yysymbol_kind_t = 34;
pub const YYSYMBOL_33_: yysymbol_kind_t = 33;
pub const YYSYMBOL_32_: yysymbol_kind_t = 32;
pub const YYSYMBOL_31_: yysymbol_kind_t = 31;
pub const YYSYMBOL_30_: yysymbol_kind_t = 30;
pub const YYSYMBOL_29_: yysymbol_kind_t = 29;
pub const YYSYMBOL_28_: yysymbol_kind_t = 28;
pub const YYSYMBOL_27_: yysymbol_kind_t = 27;
pub const YYSYMBOL_26_: yysymbol_kind_t = 26;
pub const YYSYMBOL_25_: yysymbol_kind_t = 25;
pub const YYSYMBOL_24_: yysymbol_kind_t = 24;
pub const YYSYMBOL_23_: yysymbol_kind_t = 23;
pub const YYSYMBOL_22_: yysymbol_kind_t = 22;
pub const YYSYMBOL_21_: yysymbol_kind_t = 21;
pub const YYSYMBOL_20_: yysymbol_kind_t = 20;
pub const YYSYMBOL_19_: yysymbol_kind_t = 19;
pub const YYSYMBOL_END_OF_LINE: yysymbol_kind_t = 18;
pub const YYSYMBOL_NULL_NULL: yysymbol_kind_t = 17;
pub const YYSYMBOL_BOOL_FALSE: yysymbol_kind_t = 16;
pub const YYSYMBOL_BOOL_TRUE: yysymbol_kind_t = 15;
pub const YYSYMBOL_TC_FALLBACK: yysymbol_kind_t = 14;
pub const YYSYMBOL_TC_QUOTED_STRING: yysymbol_kind_t = 13;
pub const YYSYMBOL_TC_VARNAME: yysymbol_kind_t = 12;
pub const YYSYMBOL_TC_DOLLAR_CURLY: yysymbol_kind_t = 11;
pub const YYSYMBOL_TC_OFFSET: yysymbol_kind_t = 10;
pub const YYSYMBOL_TC_LABEL: yysymbol_kind_t = 9;
pub const YYSYMBOL_TC_WHITESPACE: yysymbol_kind_t = 8;
pub const YYSYMBOL_TC_STRING: yysymbol_kind_t = 7;
pub const YYSYMBOL_TC_NUMBER: yysymbol_kind_t = 6;
pub const YYSYMBOL_TC_CONSTANT: yysymbol_kind_t = 5;
pub const YYSYMBOL_TC_RAW: yysymbol_kind_t = 4;
pub const YYSYMBOL_TC_SECTION: yysymbol_kind_t = 3;
pub const YYSYMBOL_YYUNDEF: yysymbol_kind_t = 2;
pub const YYSYMBOL_YYerror: yysymbol_kind_t = 1;
pub const YYSYMBOL_YYEOF: yysymbol_kind_t = 0;
pub const YYSYMBOL_YYEMPTY: yysymbol_kind_t = -2;
pub const INI_EMPTY: ini_tokentype = -2;
pub type yy_state_fast_t = ::core::ffi::c_int;
pub const END: ini_tokentype = 0;
pub const YYENOMEM: C2RustUnnamed_17 = -2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct yypcontext_t {
    pub yyssp: *mut yy_state_t,
    pub yytoken: yysymbol_kind_t,
}
pub const YYARGS_MAX: C2RustUnnamed_16 = 5;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const INI_UNDEF: ini_tokentype = 257;
pub const INI_error: ini_tokentype = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub union yyalloc {
    pub yyss_alloc: yy_state_t,
    pub yyvs_alloc: INI_STYPE,
}
pub type zend_ini_parser_param = _zend_ini_parser_param;
pub type ini_tokentype = ::core::ffi::c_int;
pub const END_OF_LINE: ini_tokentype = 273;
pub const NULL_NULL: ini_tokentype = 272;
pub const BOOL_FALSE: ini_tokentype = 271;
pub const BOOL_TRUE: ini_tokentype = 270;
pub const TC_FALLBACK: ini_tokentype = 269;
pub const TC_QUOTED_STRING: ini_tokentype = 268;
pub const TC_VARNAME: ini_tokentype = 267;
pub const TC_DOLLAR_CURLY: ini_tokentype = 266;
pub const TC_OFFSET: ini_tokentype = 265;
pub const TC_LABEL: ini_tokentype = 264;
pub const TC_WHITESPACE: ini_tokentype = 263;
pub const TC_STRING: ini_tokentype = 262;
pub const TC_NUMBER: ini_tokentype = 261;
pub const TC_CONSTANT: ini_tokentype = 260;
pub const TC_RAW: ini_tokentype = 259;
pub const TC_SECTION: ini_tokentype = 258;
pub type C2RustUnnamed_17 = ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_MASK: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_INI_PARSER_ENTRY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_PARSER_SECTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INI_PARSER_POP_ENTRY: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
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
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
            } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
                && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_extend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_fextend(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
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
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
pub const INI_ZVAL_IS_NUMBER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn get_int_val(mut op: *mut zval) -> ::core::ffi::c_int {
    match zval_get_type(op) as ::core::ffi::c_int {
        IS_LONG => return (*op).value.lval as ::core::ffi::c_int,
        IS_DOUBLE => return (*op).value.dval as ::core::ffi::c_int,
        IS_STRING => {
            let mut val: ::core::ffi::c_int =
                atoi(&raw mut (*(*op).value.str_0).val as *mut ::core::ffi::c_char);
            zend_string_free((*op).value.str_0 as *mut zend_string);
            return val;
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn zend_ini_do_op(
    mut type_0: ::core::ffi::c_char,
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    let mut i_result: ::core::ffi::c_int = 0;
    let mut i_op1: ::core::ffi::c_int = 0;
    let mut i_op2: ::core::ffi::c_int = 0;
    let mut str_len: ::core::ffi::c_int = 0;
    let mut str_result: [::core::ffi::c_char; 21] = [0; 21];
    i_op1 = get_int_val(op1);
    i_op2 = if crate::zend_type_core::ptr_is_present(op2.is_null()) {
        get_int_val(op2)
    } else {
        0 as ::core::ffi::c_int
    };
    match type_0 as ::core::ffi::c_int {
        124 => {
            i_result = i_op1 | i_op2;
        }
        38 => {
            i_result = i_op1 & i_op2;
        }
        94 => {
            i_result = i_op1 ^ i_op2;
        }
        126 => {
            i_result = !i_op1;
        }
        33 => {
            i_result = (crate::zend_type_core::value_is_zero(i_op1)) as ::core::ffi::c_int;
        }
        _ => {
            i_result = 0 as ::core::ffi::c_int;
        }
    }
    if ini_scanner_globals.scanner_mode != ZEND_INI_SCANNER_TYPED {
        str_len = sprintf(
            &raw mut str_result as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            i_result,
        );
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut str_result as *mut ::core::ffi::c_char,
            str_len as size_t,
            compiler_globals.ini_parser_unbuffered_errors,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = result;
        (*__z_0).value.lval = i_result as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    };
}
unsafe extern "C" fn zend_ini_init_string(mut result: *mut zval) {
    if compiler_globals.ini_parser_unbuffered_errors {
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = zend_string_init(
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = result;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    (*result).u2.extra = 0 as uint32_t;
}
unsafe extern "C" fn zend_ini_add_string(
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) {
    let mut length: ::core::ffi::c_int = 0;
    let mut op1_len: ::core::ffi::c_int = 0;
    if zval_get_type(op1) as ::core::ffi::c_int != IS_STRING {
        if compiler_globals.ini_parser_unbuffered_errors {
            let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut str: *mut zend_string = zval_get_tmp_string(op1 as *mut zval, &raw mut tmp_str);
            let mut __z: *mut zval = op1;
            let mut __s: *mut zend_string = zend_string_init(
                &raw mut (*str).val as *mut ::core::ffi::c_char,
                (*str).len,
                1 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            zend_tmp_string_release(tmp_str);
        } else {
            let mut __z_0: *mut zval = op1;
            let mut __s_0: *mut zend_string = zval_get_string_func(op1 as *mut zval);
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        }
    }
    op1_len = (*(*op1).value.str_0).len as ::core::ffi::c_int;
    if zval_get_type(op2) as ::core::ffi::c_int != IS_STRING {
        if zval_get_type(op2) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(op2 as *mut zval);
        }
    }
    length = op1_len + (*(*op2).value.str_0).len as ::core::ffi::c_int;
    let mut __z_1: *mut zval = result;
    let mut __s_1: *mut zend_string = zend_string_extend(
        (*op1).value.str_0 as *mut zend_string,
        length as size_t,
        compiler_globals.ini_parser_unbuffered_errors,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    memcpy(
        (&raw mut (*(*result).value.str_0).val as *mut ::core::ffi::c_char).offset(op1_len as isize)
            as *mut ::core::ffi::c_void,
        &raw mut (*(*op2).value.str_0).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*(*op2).value.str_0).len.wrapping_add(1 as size_t),
    );
}
unsafe extern "C" fn zend_ini_get_constant(mut result: *mut zval, mut name: *mut zval) {
    let mut c: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if memchr(
        &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ':' as i32,
        (*(*name).value.str_0).len,
    )
    .is_null()
        && {
            c = zend_get_constant((*name).value.str_0 as *mut zend_string);
            crate::zend_type_core::ptr_is_present(c.is_null())
        }
    {
        if zval_get_type(c) as ::core::ffi::c_int != IS_STRING {
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = c;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                if (zval_gc_flags((*_gc).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    == 0
                    || zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                        == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_addref(&raw mut (*_gc).gc);
                } else {
                    zval_copy_ctor_func(_z1 as *mut zval);
                }
            }
            if tmp.u1.type_info & Z_TYPE_MASK as uint32_t == IS_CONSTANT_AST as uint32_t {
                zval_update_constant_ex(&raw mut tmp, ::core::ptr::null_mut::<zend_class_entry>());
            }
            if zval_get_type(&raw mut tmp) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(&raw mut tmp);
            }
            c = &raw mut tmp;
        }
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*(*c).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*c).value.str_0).len,
            compiler_globals.ini_parser_unbuffered_errors,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if c == &raw mut tmp {
            zend_string_release(tmp.value.str_0 as *mut zend_string);
        }
        zend_string_free((*name).value.str_0 as *mut zend_string);
    } else {
        *result = *name;
    };
}
unsafe extern "C" fn zend_ini_get_var(
    mut result: *mut zval,
    mut name: *mut zval,
    mut fallback: *mut zval,
) {
    let mut curval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut envvar: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    curval = zend_get_configuration_directive((*name).value.str_0 as *mut zend_string) as *mut zval;
    if crate::zend_type_core::ptr_is_present(curval.is_null()) {
        let mut __z: *mut zval = result;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (*(*curval).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*curval).value.str_0).len,
            compiler_globals.ini_parser_unbuffered_errors,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        envvar = zend_getenv.expect("non-null function pointer")(
            &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*name).value.str_0).len,
        );
        if crate::zend_type_core::ptr_is_present(envvar.is_null()) {
            let mut __z_0: *mut zval = result;
            let mut __s_0: *mut zend_string = zend_string_init(
                envvar,
                strlen(envvar),
                compiler_globals.ini_parser_unbuffered_errors,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            _efree(envvar as *mut ::core::ffi::c_void);
        } else {
            envvar = getenv(&raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char);
            if crate::zend_type_core::ptr_is_present(envvar.is_null()) {
                let mut __z_1: *mut zval = result;
                let mut __s_1: *mut zend_string = zend_string_init(
                    envvar,
                    strlen(envvar),
                    compiler_globals.ini_parser_unbuffered_errors,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            } else if crate::zend_type_core::ptr_is_present(fallback.is_null()) {
                let mut __z_2: *mut zval = result;
                let mut __s_2: *mut zend_string = zend_string_init(
                    &raw mut (*(*fallback).value.str_0).val as *mut ::core::ffi::c_char,
                    strlen(&raw mut (*(*fallback).value.str_0).val as *mut ::core::ffi::c_char),
                    compiler_globals.ini_parser_unbuffered_errors,
                ) as *mut zend_string;
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                zend_ini_init_string(result);
            }
        }
    };
}
unsafe extern "C" fn ini_error(mut msg: *const ::core::ffi::c_char) {
    let mut error_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut error_buf_len: ::core::ffi::c_int = 0;
    let currently_parsed_filename: *const ::core::ffi::c_char =
        zend_ini_scanner_get_filename() as *const ::core::ffi::c_char;
    if crate::zend_type_core::ptr_is_present(currently_parsed_filename.is_null()) {
        error_buf_len = 128 as ::core::ffi::c_int
            + strlen(msg) as ::core::ffi::c_int
            + strlen(currently_parsed_filename) as ::core::ffi::c_int;
        error_buf = (if 0 != 0 {
            if error_buf_len <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if error_buf_len <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if error_buf_len <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if error_buf_len <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if error_buf_len <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if error_buf_len <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if error_buf_len <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if error_buf_len <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if error_buf_len <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if error_buf_len <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if error_buf_len <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if error_buf_len <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if error_buf_len <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if error_buf_len <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if error_buf_len <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if error_buf_len <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if error_buf_len <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if error_buf_len <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if error_buf_len <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if error_buf_len <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if error_buf_len <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if error_buf_len <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if error_buf_len <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if error_buf_len <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if error_buf_len <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if error_buf_len <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if error_buf_len <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if error_buf_len <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if error_buf_len <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if error_buf_len <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if error_buf_len as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(error_buf_len as size_t)
            } else {
                _emalloc_huge(error_buf_len as size_t)
            }
        } else {
            _emalloc(error_buf_len as size_t)
        }) as *mut ::core::ffi::c_char;
        sprintf(
            error_buf,
            b"%s in %s on line %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
            currently_parsed_filename,
            zend_ini_scanner_get_lineno(),
        );
    } else {
        error_buf = _estrdup(
            b"Invalid configuration directive\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if compiler_globals.ini_parser_unbuffered_errors {
        fprintf(
            stderr,
            b"PHP:  %s\0" as *const u8 as *const ::core::ffi::c_char,
            error_buf,
        );
    } else {
        zend_error(
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error_buf,
        );
    }
    _efree(error_buf as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_ini_file(
    mut fh: *mut zend_file_handle,
    mut unbuffered_errors: bool,
    mut scanner_mode: ::core::ffi::c_int,
    mut ini_parser_cb: zend_ini_parser_cb_t,
    mut arg: *mut ::core::ffi::c_void,
) -> zend_result {
    let mut retval: ::core::ffi::c_int = 0;
    let mut ini_parser_param: zend_ini_parser_param = _zend_ini_parser_param {
        ini_parser_cb: None,
        arg: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ini_parser_param.ini_parser_cb = ini_parser_cb;
    ini_parser_param.arg = arg;
    compiler_globals.ini_parser_param = &raw mut ini_parser_param as *mut _zend_ini_parser_param;
    if zend_ini_open_file_for_scanning(fh, scanner_mode) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    compiler_globals.ini_parser_unbuffered_errors = unbuffered_errors;
    retval = ini_parse();
    shutdown_ini_scanner();
    if retval == 0 as ::core::ffi::c_int {
        return SUCCESS;
    } else {
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_ini_string(
    mut str: *const ::core::ffi::c_char,
    mut unbuffered_errors: bool,
    mut scanner_mode: ::core::ffi::c_int,
    mut ini_parser_cb: zend_ini_parser_cb_t,
    mut arg: *mut ::core::ffi::c_void,
) -> zend_result {
    let mut retval: ::core::ffi::c_int = 0;
    let mut ini_parser_param: zend_ini_parser_param = _zend_ini_parser_param {
        ini_parser_cb: None,
        arg: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    ini_parser_param.ini_parser_cb = ini_parser_cb;
    ini_parser_param.arg = arg;
    compiler_globals.ini_parser_param = &raw mut ini_parser_param as *mut _zend_ini_parser_param;
    if zend_ini_prepare_string_for_scanning(str, scanner_mode) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    compiler_globals.ini_parser_unbuffered_errors = unbuffered_errors;
    retval = ini_parse();
    shutdown_ini_scanner();
    if retval == 0 as ::core::ffi::c_int {
        return SUCCESS;
    } else {
        return FAILURE;
    };
}
unsafe extern "C" fn zval_ini_dtor(mut zv: *mut zval) {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
        compiler_globals.ini_parser_unbuffered_errors;
        zend_string_release((*zv).value.str_0 as *mut zend_string);
    }
}
#[inline]
unsafe extern "C" fn convert_to_number(
    mut retval: *mut zval,
    mut str: *const ::core::ffi::c_char,
    str_len: ::core::ffi::c_int,
) -> zend_result {
    let mut type_0: uint8_t = 0;
    let mut overflow: ::core::ffi::c_int = 0;
    let mut lval: zend_long = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    type_0 = is_numeric_string_ex(
        str,
        str_len as size_t,
        &raw mut lval,
        &raw mut dval,
        0 as ::core::ffi::c_int != 0,
        &raw mut overflow,
        ::core::ptr::null_mut::<bool>(),
    );
    if crate::zend_type_core::value_is_nonzero(type_0 as ::core::ffi::c_int) {
        if type_0 as ::core::ffi::c_int == IS_LONG {
            let mut __z: *mut zval = retval;
            (*__z).value.lval = lval;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        } else if type_0 as ::core::ffi::c_int == IS_DOUBLE && crate::zend_type_core::value_is_zero(overflow) {
            let mut __z_0: *mut zval = retval;
            (*__z_0).value.dval = dval;
            (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
            return SUCCESS;
        }
    }
    return FAILURE;
}
unsafe extern "C" fn normalize_value(mut zv: *mut zval) {
    if ini_scanner_globals.scanner_mode != ZEND_INI_SCANNER_TYPED {
        return;
    }
    if (*zv).u2.extra == INI_ZVAL_IS_NUMBER as uint32_t
        && zval_get_type(zv) as ::core::ffi::c_int == IS_STRING
    {
        let mut number_rv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if convert_to_number(
            &raw mut number_rv,
            &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*zv).value.str_0).len as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
        {
            zval_ptr_dtor(zv as *mut zval);
            let mut _z1: *mut zval = zv;
            let mut _z2: *const zval = &raw mut number_rv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
    }
}
pub const YY_NULLPTR: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const YYSTACK_GAP_MAXIMUM: ::core::ffi::c_long =
    ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long - 1 as ::core::ffi::c_long;
pub const YYFINAL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YYLAST: ::core::ffi::c_int = 143 as ::core::ffi::c_int;
pub const YYNTOKENS: ::core::ffi::c_int = 45 as ::core::ffi::c_int;
pub const YYMAXUTOK: ::core::ffi::c_int = 273 as ::core::ffi::c_int;
static mut yytranslate: [yytype_int8; 274] = [
    0 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    33 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    34 as ::core::ffi::c_int as yytype_int8,
    35 as ::core::ffi::c_int as yytype_int8,
    36 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    37 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
];
static mut yytname: [*const ::core::ffi::c_char; 60] = [
    b"\"end of file\"\0" as *const u8 as *const ::core::ffi::c_char,
    b"error\0" as *const u8 as *const ::core::ffi::c_char,
    b"\"invalid token\"\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_SECTION\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_RAW\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_CONSTANT\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_NUMBER\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_STRING\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_WHITESPACE\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_LABEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_OFFSET\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_DOLLAR_CURLY\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_VARNAME\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_QUOTED_STRING\0" as *const u8 as *const ::core::ffi::c_char,
    b"TC_FALLBACK\0" as *const u8 as *const ::core::ffi::c_char,
    b"BOOL_TRUE\0" as *const u8 as *const ::core::ffi::c_char,
    b"BOOL_FALSE\0" as *const u8 as *const ::core::ffi::c_char,
    b"NULL_NULL\0" as *const u8 as *const ::core::ffi::c_char,
    b"END_OF_LINE\0" as *const u8 as *const ::core::ffi::c_char,
    b"'='\0" as *const u8 as *const ::core::ffi::c_char,
    b"':'\0" as *const u8 as *const ::core::ffi::c_char,
    b"','\0" as *const u8 as *const ::core::ffi::c_char,
    b"'.'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'\"'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'\\''\0" as *const u8 as *const ::core::ffi::c_char,
    b"'^'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'+'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'-'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'/'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'*'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'%'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'$'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'~'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'<'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'>'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'?'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'@'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'{'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'}'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'|'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'&'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'!'\0" as *const u8 as *const ::core::ffi::c_char,
    b"']'\0" as *const u8 as *const ::core::ffi::c_char,
    b"'('\0" as *const u8 as *const ::core::ffi::c_char,
    b"')'\0" as *const u8 as *const ::core::ffi::c_char,
    b"$accept\0" as *const u8 as *const ::core::ffi::c_char,
    b"statement_list\0" as *const u8 as *const ::core::ffi::c_char,
    b"statement\0" as *const u8 as *const ::core::ffi::c_char,
    b"section_string_or_value\0" as *const u8 as *const ::core::ffi::c_char,
    b"string_or_value\0" as *const u8 as *const ::core::ffi::c_char,
    b"option_offset\0" as *const u8 as *const ::core::ffi::c_char,
    b"encapsed_list\0" as *const u8 as *const ::core::ffi::c_char,
    b"var_string_list_section\0" as *const u8 as *const ::core::ffi::c_char,
    b"var_string_list\0" as *const u8 as *const ::core::ffi::c_char,
    b"expr\0" as *const u8 as *const ::core::ffi::c_char,
    b"cfg_var_ref\0" as *const u8 as *const ::core::ffi::c_char,
    b"fallback\0" as *const u8 as *const ::core::ffi::c_char,
    b"constant_literal\0" as *const u8 as *const ::core::ffi::c_char,
    b"constant_string\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
pub const YYPACT_NINF: ::core::ffi::c_int = -(46 as ::core::ffi::c_int);
static mut yypact: [yytype_int8; 76] = [
    -(46 as ::core::ffi::c_int) as yytype_int8,
    118 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    73 as ::core::ffi::c_int as yytype_int8,
    -(17 as ::core::ffi::c_int) as yytype_int8,
    81 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(34 as ::core::ffi::c_int) as yytype_int8,
    94 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(31 as ::core::ffi::c_int) as yytype_int8,
    102 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    59 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    102 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    80 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    81 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    109 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    72 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    120 as ::core::ffi::c_int as yytype_int8,
    102 as ::core::ffi::c_int as yytype_int8,
    -(20 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
];
static mut yydefact: [yytype_int8; 76] = [
    3 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    45 as ::core::ffi::c_int as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    33 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    37 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    36 as ::core::ffi::c_int as yytype_int8,
    34 as ::core::ffi::c_int as yytype_int8,
    35 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
];
static mut yypgoto: [yytype_int8; 14] = [
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(45 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    -(4 as ::core::ffi::c_int) as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    -(3 as ::core::ffi::c_int) as yytype_int8,
    -(46 as ::core::ffi::c_int) as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    -(18 as ::core::ffi::c_int) as yytype_int8,
];
static mut yydefgoto: [yytype_int8; 14] = [
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    26 as ::core::ffi::c_int as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    45 as ::core::ffi::c_int as yytype_int8,
    28 as ::core::ffi::c_int as yytype_int8,
    67 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    29 as ::core::ffi::c_int as yytype_int8,
];
static mut yytable: [yytype_int8; 144] = [
    17 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    30 as ::core::ffi::c_int as yytype_int8,
    34 as ::core::ffi::c_int as yytype_int8,
    36 as ::core::ffi::c_int as yytype_int8,
    37 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    75 as ::core::ffi::c_int as yytype_int8,
    73 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    64 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    35 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    56 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    66 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    60 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    65 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    59 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    61 as ::core::ffi::c_int as yytype_int8,
    62 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    70 as ::core::ffi::c_int as yytype_int8,
    71 as ::core::ffi::c_int as yytype_int8,
    72 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    60 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    63 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    20 as ::core::ffi::c_int as yytype_int8,
    21 as ::core::ffi::c_int as yytype_int8,
    22 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    24 as ::core::ffi::c_int as yytype_int8,
    61 as ::core::ffi::c_int as yytype_int8,
    62 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    69 as ::core::ffi::c_int as yytype_int8,
    33 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    68 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    74 as ::core::ffi::c_int as yytype_int8,
];
static mut yycheck: [yytype_int8; 144] = [
    3 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    64 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    27 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    31 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    33 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    66 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    56 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    65 as ::core::ffi::c_int as yytype_int8,
    66 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    60 as ::core::ffi::c_int as yytype_int8,
    61 as ::core::ffi::c_int as yytype_int8,
    62 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    -(1 as ::core::ffi::c_int) as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
];
static mut yystos: [yytype_int8; 76] = [
    0 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    9 as ::core::ffi::c_int as yytype_int8,
    10 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    11 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    6 as ::core::ffi::c_int as yytype_int8,
    7 as ::core::ffi::c_int as yytype_int8,
    8 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    12 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    15 as ::core::ffi::c_int as yytype_int8,
    16 as ::core::ffi::c_int as yytype_int8,
    17 as ::core::ffi::c_int as yytype_int8,
    18 as ::core::ffi::c_int as yytype_int8,
    32 as ::core::ffi::c_int as yytype_int8,
    41 as ::core::ffi::c_int as yytype_int8,
    43 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    42 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    14 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
    13 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    25 as ::core::ffi::c_int as yytype_int8,
    39 as ::core::ffi::c_int as yytype_int8,
    40 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    19 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    56 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    44 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    23 as ::core::ffi::c_int as yytype_int8,
    38 as ::core::ffi::c_int as yytype_int8,
];
static mut yyr1: [yytype_int8; 54] = [
    0 as ::core::ffi::c_int as yytype_int8,
    45 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    46 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    47 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    48 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    49 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    50 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    51 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    52 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    53 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    54 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    55 as ::core::ffi::c_int as yytype_int8,
    56 as ::core::ffi::c_int as yytype_int8,
    56 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    57 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
    58 as ::core::ffi::c_int as yytype_int8,
];
static mut yyr2: [yytype_int8; 54] = [
    0 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    4 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    2 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    3 as ::core::ffi::c_int as yytype_int8,
    5 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    0 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
    1 as ::core::ffi::c_int as yytype_int8,
];
pub const YYINITDEPTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const YYMAXDEPTH: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
unsafe extern "C" fn yypcontext_expected_tokens(
    mut yyctx: *const yypcontext_t,
    mut yyarg: *mut yysymbol_kind_t,
    mut yyargn: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut yycount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yyn: ::core::ffi::c_int =
        yypact[*(*yyctx).yyssp as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    if !(yyn == YYPACT_NINF) {
        let mut yyxbegin: ::core::ffi::c_int = if yyn < 0 as ::core::ffi::c_int {
            -yyn
        } else {
            0 as ::core::ffi::c_int
        };
        let mut yychecklim: ::core::ffi::c_int = YYLAST - yyn + 1 as ::core::ffi::c_int;
        let mut yyxend: ::core::ffi::c_int = if yychecklim < YYNTOKENS {
            yychecklim
        } else {
            YYNTOKENS
        };
        let mut yyx: ::core::ffi::c_int = 0;
        yyx = yyxbegin;
        while yyx < yyxend {
            if yycheck[(yyx + yyn) as usize] as ::core::ffi::c_int == yyx
                && yyx != YYSYMBOL_YYerror as ::core::ffi::c_int
                && 0 as ::core::ffi::c_int == 0
            {
                if crate::zend_type_core::ptr_is_absent(yyarg.is_null()) {
                    yycount += 1;
                } else if yycount == yyargn {
                    return 0 as ::core::ffi::c_int;
                } else {
                    let fresh1 = yycount;
                    yycount = yycount + 1;
                    *yyarg.offset(fresh1 as isize) = yyx as yysymbol_kind_t;
                }
            }
            yyx += 1;
        }
    }
    if crate::zend_type_core::ptr_is_present(yyarg.is_null()) && yycount == 0 as ::core::ffi::c_int && (0 as ::core::ffi::c_int) < yyargn
    {
        *yyarg.offset(0 as ::core::ffi::c_int as isize) = YYSYMBOL_YYEMPTY;
    }
    return yycount;
}
unsafe extern "C" fn yytnamerr(
    mut yyres: *mut ::core::ffi::c_char,
    mut yystr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    if *yystr as ::core::ffi::c_int == '"' as i32 {
        let mut yyn: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
        let mut yyp: *const ::core::ffi::c_char = yystr;
        loop {
            yyp = yyp.offset(1);
            match *yyp as ::core::ffi::c_int {
                39 | 44 => {
                    break;
                }
                92 => {
                    yyp = yyp.offset(1);
                    if *yyp as ::core::ffi::c_int != '\\' as i32 {
                        break;
                    }
                }
                34 => {
                    if crate::zend_type_core::ptr_is_present(yyres.is_null()) {
                        *yyres.offset(yyn as isize) = '\0' as i32 as ::core::ffi::c_char;
                    }
                    return yyn;
                }
                _ => {}
            }
            if crate::zend_type_core::ptr_is_present(yyres.is_null()) {
                *yyres.offset(yyn as isize) = *yyp;
            }
            yyn += 1;
        }
    }
    if crate::zend_type_core::ptr_is_present(yyres.is_null()) {
        return stpcpy(yyres, yystr).offset_from(yyres) as ::core::ffi::c_long;
    } else {
        return strlen(yystr) as ::core::ffi::c_long;
    };
}
unsafe extern "C" fn yy_syntax_error_arguments(
    mut yyctx: *const yypcontext_t,
    mut yyarg: *mut yysymbol_kind_t,
    mut yyargn: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut yycount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*yyctx).yytoken as ::core::ffi::c_int != YYSYMBOL_YYEMPTY as ::core::ffi::c_int {
        let mut yyn: ::core::ffi::c_int = 0;
        if crate::zend_type_core::ptr_is_present(yyarg.is_null()) {
            *yyarg.offset(yycount as isize) = (*yyctx).yytoken;
        }
        yycount += 1;
        yyn = yypcontext_expected_tokens(
            yyctx,
            if crate::zend_type_core::ptr_is_present(yyarg.is_null()) {
                yyarg.offset(1 as ::core::ffi::c_int as isize)
            } else {
                yyarg
            },
            yyargn - 1 as ::core::ffi::c_int,
        );
        if yyn == YYENOMEM as ::core::ffi::c_int {
            return YYENOMEM as ::core::ffi::c_int;
        } else {
            yycount += yyn;
        }
    }
    return yycount;
}
unsafe extern "C" fn yysyntax_error(
    mut yymsg_alloc: *mut ::core::ffi::c_long,
    mut yymsg: *mut *mut ::core::ffi::c_char,
    mut yyctx: *const yypcontext_t,
) -> ::core::ffi::c_int {
    let mut yyformat: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut yyarg: [yysymbol_kind_t; 5] = [YYSYMBOL_YYEOF; 5];
    let mut yysize: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut yycount: ::core::ffi::c_int = yy_syntax_error_arguments(
        yyctx,
        &raw mut yyarg as *mut yysymbol_kind_t,
        YYARGS_MAX as ::core::ffi::c_int,
    );
    if yycount == YYENOMEM as ::core::ffi::c_int {
        return YYENOMEM as ::core::ffi::c_int;
    }
    match yycount {
        1 => {
            yyformat = b"syntax error, unexpected %s\0" as *const u8 as *const ::core::ffi::c_char;
        }
        2 => {
            yyformat = b"syntax error, unexpected %s, expecting %s\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        3 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        4 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s or %s\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        5 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s or %s or %s\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        0 | _ => {
            yyformat = b"syntax error\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
    yysize = strlen(yyformat) as ::core::ffi::c_long
        - (2 as ::core::ffi::c_int * yycount) as ::core::ffi::c_long
        + 1 as ::core::ffi::c_long;
    let mut yyi: ::core::ffi::c_int = 0;
    yyi = 0 as ::core::ffi::c_int;
    while yyi < yycount {
        let mut yysize1: ::core::ffi::c_long = yysize
            + yytnamerr(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                yytname[yyarg[yyi as usize] as usize],
            );
        if yysize <= yysize1
            && yysize1
                <= (if (9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong)
                    < -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
                {
                    9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong
                } else {
                    -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
                }) as ::core::ffi::c_long
        {
            yysize = yysize1;
        } else {
            return YYENOMEM as ::core::ffi::c_int;
        }
        yyi += 1;
    }
    if *yymsg_alloc < yysize {
        *yymsg_alloc = 2 as ::core::ffi::c_long * yysize;
        if !(yysize <= *yymsg_alloc
            && *yymsg_alloc
                <= (if (9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong)
                    < -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
                {
                    9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong
                } else {
                    -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
                }) as ::core::ffi::c_long)
        {
            *yymsg_alloc = (if (9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong)
                < -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
            {
                9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong
            } else {
                -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulong
            }) as ::core::ffi::c_long;
        }
        return -(1 as ::core::ffi::c_int);
    }
    let mut yyp: *mut ::core::ffi::c_char = *yymsg;
    let mut yyi_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        *yyp = *yyformat;
        if !(*yyp as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        if *yyp as ::core::ffi::c_int == '%' as i32
            && *yyformat.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 's' as i32
            && yyi_0 < yycount
        {
            let fresh0 = yyi_0;
            yyi_0 = yyi_0 + 1;
            yyp = yyp.offset(yytnamerr(yyp, yytname[yyarg[fresh0 as usize] as usize]) as isize);
            yyformat = yyformat.offset(2 as ::core::ffi::c_int as isize);
        } else {
            yyp = yyp.offset(1);
            yyformat = yyformat.offset(1);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn yydestruct(
    mut yymsg: *const ::core::ffi::c_char,
    mut yykind: yysymbol_kind_t,
    mut yyvaluep: *mut INI_STYPE,
) {
    if crate::zend_type_core::ptr_is_absent(yymsg.is_null()) {
        yymsg = b"Deleting\0" as *const u8 as *const ::core::ffi::c_char;
    }
    match yykind as ::core::ffi::c_int {
        4 => {
            zval_ini_dtor(yyvaluep);
        }
        5 => {
            zval_ini_dtor(yyvaluep);
        }
        6 => {
            zval_ini_dtor(yyvaluep);
        }
        7 => {
            zval_ini_dtor(yyvaluep);
        }
        8 => {
            zval_ini_dtor(yyvaluep);
        }
        9 => {
            zval_ini_dtor(yyvaluep);
        }
        10 => {
            zval_ini_dtor(yyvaluep);
        }
        12 => {
            zval_ini_dtor(yyvaluep);
        }
        15 => {
            zval_ini_dtor(yyvaluep);
        }
        16 => {
            zval_ini_dtor(yyvaluep);
        }
        17 => {
            zval_ini_dtor(yyvaluep);
        }
        48 => {
            zval_ini_dtor(yyvaluep);
        }
        49 => {
            zval_ini_dtor(yyvaluep);
        }
        50 => {
            zval_ini_dtor(yyvaluep);
        }
        51 => {
            zval_ini_dtor(yyvaluep);
        }
        52 => {
            zval_ini_dtor(yyvaluep);
        }
        53 => {
            zval_ini_dtor(yyvaluep);
        }
        54 => {
            zval_ini_dtor(yyvaluep);
        }
        55 => {
            zval_ini_dtor(yyvaluep);
        }
        56 => {
            zval_ini_dtor(yyvaluep);
        }
        57 => {
            zval_ini_dtor(yyvaluep);
        }
        58 => {
            zval_ini_dtor(yyvaluep);
        }
        _ => {}
    };
}
unsafe extern "C" fn ini_parse() -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut yychar: ::core::ffi::c_int = 0;
    static mut yyval_default: INI_STYPE = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut yylval: INI_STYPE = yyval_default;
    let mut ini_nerrs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystate: yy_state_fast_t = 0 as yy_state_fast_t;
    let mut yyerrstatus: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystacksize: ::core::ffi::c_long = YYINITDEPTH as ::core::ffi::c_long;
    let mut yyssa: [yy_state_t; 200] = [0; 200];
    let mut yyss: *mut yy_state_t = &raw mut yyssa as *mut yy_state_t;
    let mut yyssp: *mut yy_state_t = yyss;
    let mut yyvsa: [INI_STYPE; 200] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 200];
    let mut yyvs: *mut INI_STYPE = &raw mut yyvsa as *mut INI_STYPE;
    let mut yyvsp: *mut INI_STYPE = yyvs;
    let mut yyn: ::core::ffi::c_int = 0;
    let mut yyresult: ::core::ffi::c_int = 0;
    let mut yytoken: yysymbol_kind_t = YYSYMBOL_YYEMPTY;
    let mut yyval: INI_STYPE = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut yymsgbuf: [::core::ffi::c_char; 128] = [0; 128];
    let mut yymsg: *mut ::core::ffi::c_char = &raw mut yymsgbuf as *mut ::core::ffi::c_char;
    let mut yymsg_alloc: ::core::ffi::c_long =
        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as ::core::ffi::c_long;
    let mut yylen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    yychar = INI_EMPTY as ::core::ffi::c_int;
    's_60: loop {
        (0 as ::core::ffi::c_int != 0
            && (0 as ::core::ffi::c_int <= yystate && yystate < 76 as ::core::ffi::c_int))
            as ::core::ffi::c_int;
        *yyssp = yystate as yy_state_t;
        if yyss
            .offset(yystacksize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            <= yyssp
        {
            let mut yysize: ::core::ffi::c_long =
                yyssp.offset_from(yyss) as ::core::ffi::c_long + 1 as ::core::ffi::c_long;
            if YYMAXDEPTH as ::core::ffi::c_long <= yystacksize {
                current_block = 3972396602920633861;
                break;
            }
            yystacksize *= 2 as ::core::ffi::c_long;
            if (YYMAXDEPTH as ::core::ffi::c_long) < yystacksize {
                yystacksize = YYMAXDEPTH as ::core::ffi::c_long;
            }
            let mut yyss1: *mut yy_state_t = yyss;
            let mut yyptr: *mut yyalloc = malloc(
                (yystacksize
                    * (::core::mem::size_of::<yy_state_t>() as ::core::ffi::c_long
                        + ::core::mem::size_of::<INI_STYPE>() as ::core::ffi::c_long)
                    + (::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long
                        - 1 as ::core::ffi::c_long)) as size_t,
            ) as *mut yyalloc;
            if crate::zend_type_core::ptr_is_absent(yyptr.is_null()) {
                current_block = 3972396602920633861;
                break;
            }
            let mut yynewbytes: ::core::ffi::c_long = 0;
            ::libc::memcpy(
                &raw mut (*yyptr).yyss_alloc as *mut ::core::ffi::c_void,
                yyss as *const ::core::ffi::c_void,
                (yysize as usize).wrapping_mul(::core::mem::size_of::<yy_state_t>() as usize)
                    as ::libc::size_t,
            );
            yyss = &raw mut (*yyptr).yyss_alloc;
            yynewbytes = yystacksize * ::core::mem::size_of::<yy_state_t>() as ::core::ffi::c_long
                + YYSTACK_GAP_MAXIMUM;
            yyptr = yyptr.offset(
                (yynewbytes / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long) as isize,
            );
            let mut yynewbytes_0: ::core::ffi::c_long = 0;
            ::libc::memcpy(
                &raw mut (*yyptr).yyvs_alloc as *mut ::core::ffi::c_void,
                yyvs as *const ::core::ffi::c_void,
                (yysize as usize).wrapping_mul(::core::mem::size_of::<INI_STYPE>() as usize)
                    as ::libc::size_t,
            );
            yyvs = &raw mut (*yyptr).yyvs_alloc;
            yynewbytes_0 = yystacksize * ::core::mem::size_of::<INI_STYPE>() as ::core::ffi::c_long
                + YYSTACK_GAP_MAXIMUM;
            yyptr = yyptr.offset(
                (yynewbytes_0 / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long) as isize,
            );
            if yyss1 != &raw mut yyssa as *mut yy_state_t {
                free(yyss1 as *mut ::core::ffi::c_void);
            }
            yyssp = yyss
                .offset(yysize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            yyvsp = yyvs
                .offset(yysize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            if yyss
                .offset(yystacksize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize))
                <= yyssp
            {
                current_block = 9632415021422150852;
                break;
            }
        }
        if yystate == YYFINAL {
            yyresult = 0 as ::core::ffi::c_int;
            current_block = 8212856094385614797;
            break;
        } else {
            yyn = yypact[yystate as usize] as ::core::ffi::c_int;
            if yyn == YYPACT_NINF {
                current_block = 16097005427919357821;
            } else {
                if yychar == INI_EMPTY as ::core::ffi::c_int {
                    yychar = ini_lex(&raw mut yylval);
                }
                if yychar <= END as ::core::ffi::c_int {
                    yychar = END as ::core::ffi::c_int;
                    yytoken = YYSYMBOL_YYEOF;
                    current_block = 3689906465960840878;
                } else if yychar == INI_error as ::core::ffi::c_int {
                    yychar = INI_UNDEF as ::core::ffi::c_int;
                    yytoken = YYSYMBOL_YYerror;
                    current_block = 11704919432481503413;
                } else {
                    yytoken = (if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
                        yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
                    } else {
                        YYSYMBOL_YYUNDEF as ::core::ffi::c_int
                    }) as yysymbol_kind_t;
                    current_block = 3689906465960840878;
                }
                match current_block {
                    11704919432481503413 => {}
                    _ => {
                        yyn += yytoken as ::core::ffi::c_int;
                        if yyn < 0 as ::core::ffi::c_int
                            || YYLAST < yyn
                            || yycheck[yyn as usize] as ::core::ffi::c_int
                                != yytoken as ::core::ffi::c_int
                        {
                            current_block = 16097005427919357821;
                        } else {
                            yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                            if yyn <= 0 as ::core::ffi::c_int {
                                yyn = -yyn;
                                current_block = 7308836423429800257;
                            } else {
                                if crate::zend_type_core::value_is_nonzero(yyerrstatus) {
                                    yyerrstatus -= 1;
                                }
                                yystate = yyn as yy_state_fast_t;
                                yyvsp = yyvsp.offset(1);
                                *yyvsp = yylval;
                                yychar = INI_EMPTY as ::core::ffi::c_int;
                                current_block = 9716063616770908717;
                            }
                        }
                    }
                }
            }
            match current_block {
                16097005427919357821 => {
                    yyn = yydefact[yystate as usize] as ::core::ffi::c_int;
                    if yyn == 0 as ::core::ffi::c_int {
                        yytoken = (if yychar == INI_EMPTY as ::core::ffi::c_int {
                            YYSYMBOL_YYEMPTY as ::core::ffi::c_int
                        } else if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
                            yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
                        } else {
                            YYSYMBOL_YYUNDEF as ::core::ffi::c_int
                        }) as yysymbol_kind_t;
                        if crate::zend_type_core::value_is_zero(yyerrstatus) {
                            ini_nerrs += 1;
                            let mut yyctx: yypcontext_t = yypcontext_t {
                                yyssp: yyssp,
                                yytoken: yytoken,
                            };
                            let mut yymsgp: *const ::core::ffi::c_char =
                                b"syntax error\0" as *const u8 as *const ::core::ffi::c_char;
                            let mut yysyntax_error_status: ::core::ffi::c_int = 0;
                            yysyntax_error_status = yysyntax_error(
                                &raw mut yymsg_alloc,
                                &raw mut yymsg,
                                &raw mut yyctx,
                            );
                            if yysyntax_error_status == 0 as ::core::ffi::c_int {
                                yymsgp = yymsg;
                            } else if yysyntax_error_status == -(1 as ::core::ffi::c_int) {
                                if yymsg != &raw mut yymsgbuf as *mut ::core::ffi::c_char {
                                    free(yymsg as *mut ::core::ffi::c_void);
                                }
                                yymsg = malloc(yymsg_alloc as size_t) as *mut ::core::ffi::c_char;
                                if crate::zend_type_core::ptr_is_present(yymsg.is_null()) {
                                    yysyntax_error_status = yysyntax_error(
                                        &raw mut yymsg_alloc,
                                        &raw mut yymsg,
                                        &raw mut yyctx,
                                    );
                                    yymsgp = yymsg;
                                } else {
                                    yymsg = &raw mut yymsgbuf as *mut ::core::ffi::c_char;
                                    yymsg_alloc =
                                        ::core::mem::size_of::<[::core::ffi::c_char; 128]>()
                                            as ::core::ffi::c_long;
                                    yysyntax_error_status = YYENOMEM as ::core::ffi::c_int;
                                }
                            }
                            ini_error(yymsgp);
                            if yysyntax_error_status == YYENOMEM as ::core::ffi::c_int {
                                current_block = 3972396602920633861;
                                break;
                            }
                        }
                        if yyerrstatus == 3 as ::core::ffi::c_int {
                            if yychar <= END as ::core::ffi::c_int {
                                if yychar == END as ::core::ffi::c_int {
                                    current_block = 9632415021422150852;
                                    break;
                                }
                            } else {
                                yydestruct(
                                    b"Error: discarding\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    yytoken,
                                    &raw mut yylval,
                                );
                                yychar = INI_EMPTY as ::core::ffi::c_int;
                            }
                        }
                        current_block = 11704919432481503413;
                    } else {
                        current_block = 7308836423429800257;
                    }
                }
                _ => {}
            }
            match current_block {
                7308836423429800257 => {
                    yylen = yyr2[yyn as usize] as ::core::ffi::c_int;
                    yyval = *yyvsp.offset((1 as ::core::ffi::c_int - yylen) as isize);
                    match yyn {
                        4 => {
                            (*compiler_globals.ini_parser_param)
                                .ini_parser_cb
                                .expect("non-null function pointer")(
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                                ::core::ptr::null_mut::<zval>(),
                                ZEND_INI_PARSER_SECTION,
                                (*compiler_globals.ini_parser_param).arg,
                            );
                            zend_string_release(
                                (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        5 => {
                            (*compiler_globals.ini_parser_param)
                                .ini_parser_cb
                                .expect("non-null function pointer")(
                                yyvsp.offset(-(2 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                                ZEND_INI_PARSER_ENTRY,
                                (*compiler_globals.ini_parser_param).arg,
                            );
                            compiler_globals.ini_parser_unbuffered_errors;
                            zend_string_release(
                                (*yyvsp.offset(-(2 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                            zval_ini_dtor(
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval
                            );
                        }
                        6 => {
                            (*compiler_globals.ini_parser_param)
                                .ini_parser_cb
                                .expect("non-null function pointer")(
                                yyvsp.offset(-(4 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                                yyvsp.offset(-(3 as ::core::ffi::c_int) as isize) as *mut zval,
                                ZEND_INI_PARSER_POP_ENTRY,
                                (*compiler_globals.ini_parser_param).arg,
                            );
                            zend_string_release(
                                (*yyvsp.offset(-(4 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                            zval_ini_dtor(
                                yyvsp.offset(-(3 as ::core::ffi::c_int) as isize) as *mut zval
                            );
                            zval_ini_dtor(
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval
                            );
                        }
                        7 => {
                            (*compiler_globals.ini_parser_param)
                                .ini_parser_cb
                                .expect("non-null function pointer")(
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                                ::core::ptr::null_mut::<zval>(),
                                ZEND_INI_PARSER_ENTRY,
                                (*compiler_globals.ini_parser_param).arg,
                            );
                            zend_string_release(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        9 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        10 => {
                            zend_ini_init_string(&raw mut yyval);
                        }
                        11 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                            normalize_value(&raw mut yyval);
                        }
                        12 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        13 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        14 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        15 => {
                            zend_ini_init_string(&raw mut yyval);
                        }
                        16 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        17 => {
                            zend_ini_init_string(&raw mut yyval);
                        }
                        18 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        19 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        20 => {
                            zend_ini_init_string(&raw mut yyval);
                        }
                        21 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        22 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        23 => {
                            yyval = *yyvsp.offset(-(1 as ::core::ffi::c_int) as isize);
                        }
                        24 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        25 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        26 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(3 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        27 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        28 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        29 => {
                            yyval = *yyvsp.offset(-(1 as ::core::ffi::c_int) as isize);
                        }
                        30 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        31 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(0 as ::core::ffi::c_int as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        32 => {
                            zend_ini_add_string(
                                &raw mut yyval,
                                yyvsp.offset(-(3 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        33 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        34 => {
                            zend_ini_do_op(
                                '|' as i32 as ::core::ffi::c_char,
                                &raw mut yyval,
                                yyvsp.offset(-(2 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                        }
                        35 => {
                            zend_ini_do_op(
                                '&' as i32 as ::core::ffi::c_char,
                                &raw mut yyval,
                                yyvsp.offset(-(2 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                        }
                        36 => {
                            zend_ini_do_op(
                                '^' as i32 as ::core::ffi::c_char,
                                &raw mut yyval,
                                yyvsp.offset(-(2 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                        }
                        37 => {
                            zend_ini_do_op(
                                '~' as i32 as ::core::ffi::c_char,
                                &raw mut yyval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                            );
                        }
                        38 => {
                            zend_ini_do_op(
                                '!' as i32 as ::core::ffi::c_char,
                                &raw mut yyval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                            );
                        }
                        39 => {
                            yyval = *yyvsp.offset(-(1 as ::core::ffi::c_int) as isize);
                        }
                        40 => {
                            zend_ini_get_var(
                                &raw mut yyval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                                ::core::ptr::null_mut::<zval>(),
                            );
                            zend_string_free(
                                (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        41 => {
                            zend_ini_get_var(
                                &raw mut yyval,
                                yyvsp.offset(-(3 as ::core::ffi::c_int) as isize) as *mut zval,
                                yyvsp.offset(-(1 as ::core::ffi::c_int) as isize) as *mut zval,
                            );
                            zend_string_free(
                                (*yyvsp.offset(-(3 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                            zend_string_free(
                                (*yyvsp.offset(-(1 as ::core::ffi::c_int) as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                        }
                        42 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        43 => {
                            zend_ini_init_string(&raw mut yyval);
                        }
                        44 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        45 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        46 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        47 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        48 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        49 => {
                            zend_ini_get_constant(
                                &raw mut yyval,
                                yyvsp.offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                            );
                        }
                        50 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        51 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                            yyval.u2.extra = INI_ZVAL_IS_NUMBER as uint32_t;
                        }
                        52 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        53 => {
                            yyval = *yyvsp.offset(0 as ::core::ffi::c_int as isize);
                        }
                        3 | _ => {}
                    }
                    yyvsp = yyvsp.offset(-(yylen as isize));
                    yyssp = yyssp.offset(-(yylen as isize));
                    yylen = 0 as ::core::ffi::c_int;
                    yyvsp = yyvsp.offset(1);
                    *yyvsp = yyval;
                    let yylhs: ::core::ffi::c_int =
                        yyr1[yyn as usize] as ::core::ffi::c_int - YYNTOKENS;
                    let yyi: ::core::ffi::c_int = yypgoto[yylhs as usize] as ::core::ffi::c_int
                        + *yyssp as ::core::ffi::c_int;
                    yystate = (if 0 as ::core::ffi::c_int <= yyi
                        && yyi <= YYLAST
                        && yycheck[yyi as usize] as ::core::ffi::c_int
                            == *yyssp as ::core::ffi::c_int
                    {
                        yytable[yyi as usize] as ::core::ffi::c_int
                    } else {
                        yydefgoto[yylhs as usize] as ::core::ffi::c_int
                    }) as yy_state_fast_t;
                }
                11704919432481503413 => {
                    yyerrstatus = 3 as ::core::ffi::c_int;
                    loop {
                        yyn = yypact[yystate as usize] as ::core::ffi::c_int;
                        if !(yyn == YYPACT_NINF) {
                            yyn += YYSYMBOL_YYerror as ::core::ffi::c_int;
                            if 0 as ::core::ffi::c_int <= yyn
                                && yyn <= YYLAST
                                && yycheck[yyn as usize] as ::core::ffi::c_int
                                    == YYSYMBOL_YYerror as ::core::ffi::c_int
                            {
                                yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                                if (0 as ::core::ffi::c_int) < yyn {
                                    break;
                                }
                            }
                        }
                        if yyssp == yyss {
                            current_block = 9632415021422150852;
                            break 's_60;
                        }
                        yydestruct(
                            b"Error: popping\0" as *const u8 as *const ::core::ffi::c_char,
                            yystos[yystate as usize] as yysymbol_kind_t,
                            yyvsp,
                        );
                        yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
                        yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
                        yystate = *yyssp as yy_state_fast_t;
                    }
                    yyvsp = yyvsp.offset(1);
                    *yyvsp = yylval;
                    yystate = yyn as yy_state_fast_t;
                }
                _ => {}
            }
            yyssp = yyssp.offset(1);
        }
    }
    match current_block {
        3972396602920633861 => {
            ini_error(b"memory exhausted\0" as *const u8 as *const ::core::ffi::c_char);
            yyresult = 2 as ::core::ffi::c_int;
        }
        9632415021422150852 => {
            yyresult = 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    if yychar != INI_EMPTY as ::core::ffi::c_int {
        yytoken = (if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
            yytranslate[yychar as usize] as yysymbol_kind_t as ::core::ffi::c_int
        } else {
            YYSYMBOL_YYUNDEF as ::core::ffi::c_int
        }) as yysymbol_kind_t;
        yydestruct(
            b"Cleanup: discarding lookahead\0" as *const u8 as *const ::core::ffi::c_char,
            yytoken,
            &raw mut yylval,
        );
    }
    yyvsp = yyvsp.offset(-(yylen as isize));
    yyssp = yyssp.offset(-(yylen as isize));
    while yyssp != yyss {
        yydestruct(
            b"Cleanup: popping\0" as *const u8 as *const ::core::ffi::c_char,
            yystos[*yyssp as ::core::ffi::c_int as usize] as yysymbol_kind_t,
            yyvsp,
        );
        yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
        yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
    }
    if yyss != &raw mut yyssa as *mut yy_state_t {
        free(yyss as *mut ::core::ffi::c_void);
    }
    if yymsg != &raw mut yymsgbuf as *mut ::core::ffi::c_char {
        free(yymsg as *mut ::core::ffi::c_void);
    }
    return yyresult;
}
pub const ZEND_INI_SCANNER_TYPED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
