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

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_is_auto_global(name: *mut zend_string) -> bool;
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_parse_ini_file(
        fh: *mut zend_file_handle,
        unbuffered_errors: bool,
        scanner_mode: ::core::ffi::c_int,
        ini_parser_cb: zend_ini_parser_cb_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn object_and_properties_init(
        arg: *mut zval,
        ce: *mut zend_class_entry,
        properties: *mut HashTable,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_new_interned_string: zend_new_interned_string_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_stream_init_fp(
        handle: *mut zend_file_handle,
        fp: *mut FILE,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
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
    static mut core_globals: _php_core_globals;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct browser_data {
    pub htab: *mut HashTable,
    pub kv: *mut browscap_kv,
    pub kv_used: uint32_t,
    pub kv_size: uint32_t,
    pub filename: [::core::ffi::c_char; 4096],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct browscap_kv {
    pub key: *mut zend_string,
    pub value: *mut zend_string,
}
pub type browscap_parser_ctx = _browscap_parser_ctx;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _browscap_parser_ctx {
    pub bdata: *mut browser_data,
    pub current_entry: *mut browscap_entry,
    pub current_section_name: *mut zend_string,
    pub str_interned: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct browscap_entry {
    pub pattern: *mut zend_string,
    pub parent: *mut zend_string,
    pub kv_start: uint32_t,
    pub kv_end: uint32_t,
    pub contains_start: [uint16_t; 5],
    pub contains_len: [uint8_t; 5],
    pub prefix_len: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_browscap_globals {
    pub activation_bdata: browser_data,
}
pub type zend_browscap_globals = _zend_browscap_globals;
pub const UINT16_MAX: ::core::ffi::c_int = 65535 as ::core::ffi::c_int;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_PARSER_ENTRY: ::core::ffi::c_int = 1;
pub const ZEND_INI_PARSER_SECTION: ::core::ffi::c_int = 2;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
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
    } else if check_null as ::core::ffi::c_int != 0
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
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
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
    } else if check_null as ::core::ffi::c_int != 0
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
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong);
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong);
        }
    } else if len != 0 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_new_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if needle_len == 1 as size_t {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (needle_len == 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if !p.is_null() {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
pub const BROWSCAP_NUM_CONTAINS: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
static mut global_bdata: browser_data = browser_data {
    htab: ::core::ptr::null::<HashTable>() as *mut HashTable,
    kv: ::core::ptr::null::<browscap_kv>() as *mut browscap_kv,
    kv_used: 0,
    kv_size: 0,
    filename: [0; 4096],
};
#[no_mangle]
pub static mut browscap_globals: zend_browscap_globals = _zend_browscap_globals {
    activation_bdata: browser_data {
        htab: ::core::ptr::null::<HashTable>() as *mut HashTable,
        kv: ::core::ptr::null::<browscap_kv>() as *mut browscap_kv,
        kv_used: 0,
        kv_size: 0,
        filename: [0; 4096],
    },
};
pub const DEFAULT_SECTION_NAME: [::core::ffi::c_char; 36] = unsafe {
    ::core::mem::transmute::<[u8; 36], [::core::ffi::c_char; 36]>(
        *b"Default Browser Capability Settings\0",
    )
};
unsafe extern "C" fn browscap_entry_dtor(mut zvalue: *mut zval) {
    let mut entry: *mut browscap_entry = (*zvalue).value.ptr as *mut browscap_entry;
    zend_string_release_ex(
        (*entry).pattern as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    if !(*entry).parent.is_null() {
        zend_string_release_ex(
            (*entry).parent as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    _efree(entry as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn browscap_entry_dtor_persistent(mut zvalue: *mut zval) {
    let mut entry: *mut browscap_entry = (*zvalue).value.ptr as *mut browscap_entry;
    zend_string_release_ex(
        (*entry).pattern as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
    );
    if !(*entry).parent.is_null() {
        zend_string_release_ex(
            (*entry).parent as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
    }
    if 1 as ::core::ffi::c_int != 0 {
        free(entry as *mut ::core::ffi::c_void);
    } else {
        _efree(entry as *mut ::core::ffi::c_void);
    };
}
#[inline]
unsafe extern "C" fn is_placeholder(mut c: ::core::ffi::c_char) -> bool {
    return c as ::core::ffi::c_int == '?' as i32 || c as ::core::ffi::c_int == '*' as i32;
}
unsafe extern "C" fn browscap_compute_prefix_len(mut pattern: *const zend_string) -> uint8_t {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*pattern).len {
        if is_placeholder(
            *(&raw const (*pattern).val as *const ::core::ffi::c_char).offset(i as isize),
        ) {
            break;
        }
        i = i.wrapping_add(1);
    }
    return (if i < 255 as size_t { i } else { 255 as size_t }) as uint8_t;
}
unsafe extern "C" fn browscap_compute_contains(
    mut pattern: *mut zend_string,
    mut start_pos: size_t,
    mut contains_start: *mut uint16_t,
    mut contains_len: *mut uint8_t,
) -> size_t {
    let mut i: size_t = start_pos;
    while i < (*pattern).len {
        if !is_placeholder(
            *(&raw mut (*pattern).val as *mut ::core::ffi::c_char).offset(i as isize),
        ) {
            if i.wrapping_add(1 as size_t) < (*pattern).len
                && !is_placeholder(
                    *(&raw mut (*pattern).val as *mut ::core::ffi::c_char)
                        .offset(i.wrapping_add(1 as size_t) as isize),
                )
            {
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    *contains_start = i as uint16_t;
    while i < (*pattern).len {
        if is_placeholder(*(&raw mut (*pattern).val as *mut ::core::ffi::c_char).offset(i as isize))
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    *contains_len = (if i.wrapping_sub(*contains_start as size_t) < 255 as size_t {
        i.wrapping_sub(*contains_start as size_t)
    } else {
        255 as size_t
    }) as uint8_t;
    return i;
}
unsafe extern "C" fn browscap_compute_regex_len(mut pattern: *const zend_string) -> size_t {
    let mut i: size_t = 0;
    let mut len: size_t = (*pattern).len;
    i = 0 as size_t;
    while i < (*pattern).len {
        match *(&raw const (*pattern).val as *const ::core::ffi::c_char).offset(i as isize)
            as ::core::ffi::c_int
        {
            42 | 46 | 92 | 40 | 41 | 126 | 43 => {
                len = len.wrapping_add(1);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    return len
        .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
        .wrapping_sub(1 as size_t);
}
unsafe extern "C" fn browscap_convert_pattern(
    mut pattern: *const zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut i: size_t = 0;
    let mut j: size_t = 0 as size_t;
    let mut t: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    res = zend_string_alloc(browscap_compute_regex_len(pattern), persistent) as *mut zend_string;
    t = &raw mut (*res).val as *mut ::core::ffi::c_char;
    let fresh2 = j;
    j = j.wrapping_add(1);
    *t.offset(fresh2 as isize) = '~' as i32 as ::core::ffi::c_char;
    let fresh3 = j;
    j = j.wrapping_add(1);
    *t.offset(fresh3 as isize) = '^' as i32 as ::core::ffi::c_char;
    i = 0 as size_t;
    while i < (*pattern).len {
        let mut c: ::core::ffi::c_char =
            *(&raw const (*pattern).val as *const ::core::ffi::c_char).offset(i as isize);
        match c as ::core::ffi::c_int {
            63 => {
                *t.offset(j as isize) = '.' as i32 as ::core::ffi::c_char;
            }
            42 => {
                let fresh4 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh4 as isize) = '.' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '*' as i32 as ::core::ffi::c_char;
            }
            46 => {
                let fresh5 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh5 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '.' as i32 as ::core::ffi::c_char;
            }
            92 => {
                let fresh6 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh6 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '\\' as i32 as ::core::ffi::c_char;
            }
            40 => {
                let fresh7 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh7 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '(' as i32 as ::core::ffi::c_char;
            }
            41 => {
                let fresh8 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh8 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = ')' as i32 as ::core::ffi::c_char;
            }
            126 => {
                let fresh9 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh9 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '~' as i32 as ::core::ffi::c_char;
            }
            43 => {
                let fresh10 = j;
                j = j.wrapping_add(1);
                *t.offset(fresh10 as isize) = '\\' as i32 as ::core::ffi::c_char;
                *t.offset(j as isize) = '+' as i32 as ::core::ffi::c_char;
            }
            _ => {
                *t.offset(j as isize) =
                    zend_tolower_map[c as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
            }
        }
        i = i.wrapping_add(1);
        j = j.wrapping_add(1);
    }
    let fresh11 = j;
    j = j.wrapping_add(1);
    *t.offset(fresh11 as isize) = '$' as i32 as ::core::ffi::c_char;
    let fresh12 = j;
    j = j.wrapping_add(1);
    *t.offset(fresh12 as isize) = '~' as i32 as ::core::ffi::c_char;
    *t.offset(j as isize) = 0 as ::core::ffi::c_char;
    (*res).len = j;
    return res;
}
unsafe extern "C" fn browscap_intern_str(
    mut ctx: *mut browscap_parser_ctx,
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut interned: *mut zend_string =
        zend_hash_find_ptr(&raw mut (*ctx).str_interned, str as *mut zend_string)
            as *mut zend_string;
    if !interned.is_null() {
        zend_string_addref(interned as *mut zend_string);
    } else {
        interned = zend_string_copy(str as *mut zend_string) as *mut zend_string;
        if persistent {
            interned = zend_new_interned_string.expect("non-null function pointer")(
                interned as *mut zend_string,
            ) as *mut zend_string;
        }
        zend_hash_add_new_ptr(
            &raw mut (*ctx).str_interned,
            interned as *mut zend_string,
            interned as *mut ::core::ffi::c_void,
        );
    }
    return interned;
}
unsafe extern "C" fn browscap_intern_str_ci(
    mut ctx: *mut browscap_parser_ctx,
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut interned: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut use_heap: bool = false;
    use_heap = ((24 as size_t)
        .wrapping_add((*str).len)
        .wrapping_add(1 as size_t)
        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    lcname = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (24 as size_t)
                        .wrapping_add((*str).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            } else {
                _emalloc_huge(
                    (24 as size_t)
                        .wrapping_add((*str).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            _emalloc(
                (24 as size_t)
                    .wrapping_add((*str).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((24 as size_t)
                .wrapping_add((*str).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut zend_string;
    zend_gc_set_refcount(&raw mut (*lcname).gc, 1 as uint32_t);
    (*lcname).gc.u.type_info = GC_STRING as uint32_t;
    (*lcname).h = 0 as zend_ulong;
    (*lcname).len = (*str).len;
    zend_str_tolower_copy(
        &raw mut (*lcname).val as *mut ::core::ffi::c_char,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
    );
    interned = zend_hash_find_ptr(&raw mut (*ctx).str_interned, lcname as *mut zend_string)
        as *mut zend_string;
    if !interned.is_null() {
        zend_string_addref(interned as *mut zend_string);
    } else {
        interned = zend_string_init(
            &raw mut (*lcname).val as *mut ::core::ffi::c_char,
            (*lcname).len,
            persistent,
        ) as *mut zend_string;
        if persistent {
            interned = zend_new_interned_string.expect("non-null function pointer")(
                interned as *mut zend_string,
            ) as *mut zend_string;
        }
        zend_hash_add_new_ptr(
            &raw mut (*ctx).str_interned,
            interned as *mut zend_string,
            interned as *mut ::core::ffi::c_void,
        );
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(lcname as *mut ::core::ffi::c_void);
    }
    return interned;
}
unsafe extern "C" fn browscap_add_kv(
    mut bdata: *mut browser_data,
    mut key: *mut zend_string,
    mut value: *mut zend_string,
    mut persistent: bool,
) {
    if (*bdata).kv_used == (*bdata).kv_size {
        (*bdata).kv_size = (*bdata).kv_size.wrapping_mul(2 as uint32_t);
        (*bdata).kv = (if persistent as ::core::ffi::c_int != 0 {
            _safe_realloc(
                (*bdata).kv as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<browscap_kv>() as size_t,
                (*bdata).kv_size as size_t,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*bdata).kv as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<browscap_kv>() as size_t,
                (*bdata).kv_size as size_t,
                0 as size_t,
            )
        }) as *mut browscap_kv;
    }
    let ref mut fresh0 = (*(*bdata).kv.offset((*bdata).kv_used as isize)).key;
    *fresh0 = key;
    let ref mut fresh1 = (*(*bdata).kv.offset((*bdata).kv_used as isize)).value;
    *fresh1 = value;
    (*bdata).kv_used = (*bdata).kv_used.wrapping_add(1);
}
unsafe extern "C" fn browscap_entry_add_kv_to_existing_array(
    mut bdata: *mut browser_data,
    mut entry: *mut browscap_entry,
    mut ht: *mut HashTable,
) {
    let mut i: uint32_t = (*entry).kv_start;
    while i < (*entry).kv_end {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = (*(*bdata).kv.offset(i as isize)).value;
        (*__z).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_add(
            ht,
            (*(*bdata).kv.offset(i as isize)).key as *mut zend_string,
            &raw mut tmp,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn browscap_entry_to_array(
    mut bdata: *mut browser_data,
    mut entry: *mut browscap_entry,
) -> *mut HashTable {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ht: *mut HashTable = if 0 != 0 {
        if ((2 as ::core::ffi::c_int
            + (if !(*entry).parent.is_null() {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            })) as uint32_t)
            .wrapping_add((*entry).kv_end.wrapping_sub((*entry).kv_start))
            <= HT_MIN_SIZE as uint32_t
        {
            _zend_new_array_0()
        } else {
            _zend_new_array(
                ((2 as ::core::ffi::c_int
                    + (if !(*entry).parent.is_null() {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t)
                    .wrapping_add((*entry).kv_end.wrapping_sub((*entry).kv_start)),
            )
        }
    } else {
        _zend_new_array(
            ((2 as ::core::ffi::c_int
                + (if !(*entry).parent.is_null() {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t)
                .wrapping_add((*entry).kv_end.wrapping_sub((*entry).kv_start)),
        )
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        browscap_convert_pattern((*entry).pattern, 0 as ::core::ffi::c_int != 0);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let mut key: *mut zend_string = zend_string_init(
        b"browser_name_regex\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"browser_name_regex\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*key).h = zend_inline_hash_func(
        b"browser_name_regex\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
    );
    zend_hash_add_new(ht, key as *mut zend_string, &raw mut tmp);
    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
    let mut __z_0: *mut zval = &raw mut tmp;
    let mut __s_0: *mut zend_string = (*entry).pattern;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_0).gc);
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    key = zend_string_init(
        b"browser_name_pattern\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"browser_name_pattern\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*key).h = zend_inline_hash_func(
        b"browser_name_pattern\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
    );
    zend_hash_add_new(ht, key as *mut zend_string, &raw mut tmp);
    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
    if !(*entry).parent.is_null() {
        let mut __z_1: *mut zval = &raw mut tmp;
        let mut __s_1: *mut zend_string = (*entry).parent;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        if zval_gc_flags((*__s_1).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_1).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_add_new(
            ht,
            *zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize),
            &raw mut tmp,
        );
    }
    browscap_entry_add_kv_to_existing_array(bdata, entry, ht);
    return ht;
}
unsafe extern "C" fn php_browscap_parser_cb(
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
    mut callback_type: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut ctx: *mut browscap_parser_ctx = arg as *mut browscap_parser_ctx;
    let mut bdata: *mut browser_data = (*ctx).bdata;
    let mut persistent: bool =
        zval_gc_flags((*(*bdata).htab).gc.u.type_info) & IS_ARRAY_PERSISTENT as uint32_t != 0;
    if arg1.is_null() {
        return;
    }
    match callback_type {
        ZEND_INI_PARSER_ENTRY => {
            if !(*ctx).current_entry.is_null() && !arg2.is_null() {
                let mut new_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                if (*(*arg2).value.str_0).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*arg2).value.str_0).len,
                        b"on\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                    || (*(*arg2).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg2).value.str_0).len,
                            b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    || (*(*arg2).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg2).value.str_0).len,
                            b"true\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                {
                    new_value = zend_one_char_string['1' as i32 as usize] as *mut zend_string;
                } else if (*(*arg2).value.str_0).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*arg2).value.str_0).len,
                        b"no\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                    || (*(*arg2).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg2).value.str_0).len,
                            b"off\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    || (*(*arg2).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg2).value.str_0).len,
                            b"none\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    || (*(*arg2).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                            (*(*arg2).value.str_0).len,
                            b"false\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                {
                    new_value = zend_empty_string as *mut zend_string;
                } else {
                    new_value = browscap_intern_str(
                        ctx,
                        (*arg2).value.str_0 as *mut zend_string,
                        persistent,
                    );
                }
                if (*(*arg1).value.str_0).len
                    == (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                        .len
                    && zend_binary_strcasecmp(
                        &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char,
                        (*(*arg1).value.str_0).len,
                        &raw mut (**zend_known_strings
                            .offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                        .val as *mut ::core::ffi::c_char,
                        (**zend_known_strings
                            .offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                        .len,
                    ) == 0
                {
                    if !(*ctx).current_section_name.is_null()
                        && ((*(*ctx).current_section_name).len == (*(*arg2).value.str_0).len
                            && zend_binary_strcasecmp(
                                &raw mut (*(*ctx).current_section_name).val
                                    as *mut ::core::ffi::c_char,
                                (*(*ctx).current_section_name).len,
                                &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char,
                                (*(*arg2).value.str_0).len,
                            ) == 0)
                    {
                        zend_error(
                            E_CORE_ERROR,
                            b"Invalid browscap ini file: 'Parent' value cannot be same as the section name: %s (in file %s)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*ctx).current_section_name).val
                                as *mut ::core::ffi::c_char,
                            zend_ini_string_ex(
                                b"browscap\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"browscap\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                0 as ::core::ffi::c_int,
                                ::core::ptr::null_mut::<bool>(),
                            ),
                        );
                        return;
                    }
                    if !(*(*ctx).current_entry).parent.is_null() {
                        zend_string_release((*(*ctx).current_entry).parent as *mut zend_string);
                    }
                    (*(*ctx).current_entry).parent = new_value;
                } else {
                    let mut new_key: *mut zend_string = browscap_intern_str_ci(
                        ctx,
                        (*arg1).value.str_0 as *mut zend_string,
                        persistent,
                    );
                    browscap_add_kv(bdata, new_key, new_value, persistent);
                    (*(*ctx).current_entry).kv_end = (*bdata).kv_used;
                }
            }
        }
        ZEND_INI_PARSER_SECTION => {
            let mut entry: *mut browscap_entry = ::core::ptr::null_mut::<browscap_entry>();
            let mut pattern: *mut zend_string = (*arg1).value.str_0 as *mut zend_string;
            let mut pos: size_t = 0;
            let mut i: ::core::ffi::c_int = 0;
            if (*pattern).len > UINT16_MAX as size_t {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Skipping excessively long pattern of length %zd\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*pattern).len,
                );
            } else {
                if persistent {
                    pattern = zend_new_interned_string.expect("non-null function pointer")(
                        zend_string_copy(pattern as *mut zend_string),
                    ) as *mut zend_string;
                    if zval_gc_flags((*pattern).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
                        (*arg1).u1.v.type_flags = 0 as uint8_t;
                    } else {
                        zend_string_release(pattern as *mut zend_string);
                    }
                }
                (*ctx).current_entry = (if persistent as ::core::ffi::c_int != 0 {
                    __zend_malloc(::core::mem::size_of::<browscap_entry>() as size_t)
                } else if 0 != 0 {
                    if ::core::mem::size_of::<browscap_entry>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 16 as usize {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 24 as usize {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 32 as usize {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 40 as usize {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 48 as usize {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 56 as usize {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 64 as usize {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 80 as usize {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 96 as usize {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 112 as usize {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 128 as usize {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 160 as usize {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 192 as usize {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 224 as usize {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 256 as usize {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 320 as usize {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 384 as usize {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 448 as usize {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 512 as usize {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 640 as usize {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 768 as usize {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 896 as usize {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 1024 as usize {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 1280 as usize {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 1536 as usize {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 1792 as usize {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 2048 as usize {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 2560 as usize {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize <= 3072 as usize {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<browscap_entry>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<browscap_entry>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<browscap_entry>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<browscap_entry>() as size_t)
                }) as *mut browscap_entry;
                entry = (*ctx).current_entry;
                zend_hash_update_ptr(
                    (*bdata).htab,
                    pattern as *mut zend_string,
                    entry as *mut ::core::ffi::c_void,
                );
                if !(*ctx).current_section_name.is_null() {
                    zend_string_release((*ctx).current_section_name as *mut zend_string);
                }
                (*ctx).current_section_name =
                    zend_string_copy(pattern as *mut zend_string) as *mut zend_string;
                (*entry).pattern =
                    zend_string_copy(pattern as *mut zend_string) as *mut zend_string;
                (*entry).kv_start = (*bdata).kv_used;
                (*entry).kv_end = (*entry).kv_start;
                (*entry).parent = ::core::ptr::null_mut::<zend_string>();
                (*entry).prefix_len = browscap_compute_prefix_len(pattern);
                pos = (*entry).prefix_len as size_t;
                i = 0 as ::core::ffi::c_int;
                while i < BROWSCAP_NUM_CONTAINS {
                    pos = browscap_compute_contains(
                        pattern,
                        pos,
                        (&raw mut (*entry).contains_start as *mut uint16_t).offset(i as isize)
                            as *mut uint16_t,
                        (&raw mut (*entry).contains_len as *mut uint8_t).offset(i as isize)
                            as *mut uint8_t,
                    );
                    i += 1;
                }
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn browscap_read_file(
    mut filename: *mut ::core::ffi::c_char,
    mut browdata: *mut browser_data,
    mut persistent: bool,
) -> zend_result {
    let mut fh: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_15 {
            fp: ::core::ptr::null_mut::<FILE>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        opened_path: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        primary_script: false,
        in_list: false,
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
    };
    let mut ctx: browscap_parser_ctx = _browscap_parser_ctx {
        bdata: ::core::ptr::null_mut::<browser_data>(),
        current_entry: ::core::ptr::null_mut::<browscap_entry>(),
        current_section_name: ::core::ptr::null_mut::<zend_string>(),
        str_interned: _zend_array {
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
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
    };
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if filename.is_null()
        || *filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        return FAILURE;
    }
    fp = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        zend_error(
            E_CORE_WARNING,
            b"Cannot open \"%s\" for reading\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return FAILURE;
    }
    zend_stream_init_fp(&raw mut fh, fp, filename);
    (*browdata).htab = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(::core::mem::size_of::<HashTable>() as size_t)
    } else if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        (*browdata).htab,
        0 as uint32_t,
        if persistent as ::core::ffi::c_int != 0 {
            Some(browscap_entry_dtor_persistent as unsafe extern "C" fn(*mut zval) -> ())
        } else {
            Some(browscap_entry_dtor as unsafe extern "C" fn(*mut zval) -> ())
        },
        persistent,
    );
    (*browdata).kv_size = (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as uint32_t;
    (*browdata).kv_used = 0 as uint32_t;
    (*browdata).kv = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (::core::mem::size_of::<browscap_kv>() as size_t)
                .wrapping_mul((*browdata).kv_size as size_t),
        )
    } else if 0 != 0 {
        if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<browscap_kv>() as usize)
            .wrapping_mul((*browdata).kv_size as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<browscap_kv>() as size_t)
                    .wrapping_mul((*browdata).kv_size as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<browscap_kv>() as size_t)
                    .wrapping_mul((*browdata).kv_size as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<browscap_kv>() as size_t)
                .wrapping_mul((*browdata).kv_size as size_t),
        )
    }) as *mut browscap_kv;
    ctx.bdata = browdata;
    ctx.current_entry = ::core::ptr::null_mut::<browscap_entry>();
    ctx.current_section_name = ::core::ptr::null_mut::<zend_string>();
    _zend_hash_init(&raw mut ctx.str_interned, 8 as uint32_t, None, persistent);
    zend_parse_ini_file(
        &raw mut fh,
        persistent,
        ZEND_INI_SCANNER_RAW,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut zval,
                    *mut zval,
                    *mut zval,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> (),
            >,
            zend_ini_parser_cb_t,
        >(Some(
            php_browscap_parser_cb
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zval,
                    *mut zval,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> (),
        )),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    if !ctx.current_section_name.is_null() {
        zend_string_release(ctx.current_section_name as *mut zend_string);
    }
    zend_hash_destroy(&raw mut ctx.str_interned);
    zend_destroy_file_handle(&raw mut fh);
    return SUCCESS;
}
unsafe extern "C" fn browscap_bdata_dtor(mut bdata: *mut browser_data, mut persistent: bool) {
    if !(*bdata).htab.is_null() {
        let mut i: uint32_t = 0;
        zend_hash_destroy((*bdata).htab);
        if persistent as ::core::ffi::c_int != 0 {
            free((*bdata).htab as *mut ::core::ffi::c_void);
        } else {
            _efree((*bdata).htab as *mut ::core::ffi::c_void);
        };
        (*bdata).htab = ::core::ptr::null_mut::<HashTable>();
        i = 0 as uint32_t;
        while i < (*bdata).kv_used {
            zend_string_release((*(*bdata).kv.offset(i as isize)).key as *mut zend_string);
            zend_string_release((*(*bdata).kv.offset(i as isize)).value as *mut zend_string);
            i = i.wrapping_add(1);
        }
        if persistent as ::core::ffi::c_int != 0 {
            free((*bdata).kv as *mut ::core::ffi::c_void);
        } else {
            _efree((*bdata).kv as *mut ::core::ffi::c_void);
        };
        (*bdata).kv = ::core::ptr::null_mut::<browscap_kv>();
    }
    (*bdata).filename[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn OnChangeBrowscap(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if stage == PHP_INI_STAGE_STARTUP {
        return SUCCESS as ::core::ffi::c_int;
    } else if stage == PHP_INI_STAGE_ACTIVATE {
        let mut bdata: *mut browser_data = &raw mut browscap_globals.activation_bdata;
        if (*bdata).filename[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '\0' as i32
        {
            browscap_bdata_dtor(bdata, 0 as ::core::ffi::c_int != 0);
        }
        if tsrm_realpath(
            &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            &raw mut (*bdata).filename as *mut ::core::ffi::c_char,
        )
        .is_null()
        {
            return FAILURE as ::core::ffi::c_int;
        }
        return SUCCESS as ::core::ffi::c_int;
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_browscap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut browscap: *mut ::core::ffi::c_char = zend_ini_string_ex(
        b"browscap\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"browscap\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    if !browscap.is_null()
        && *browscap.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
    {
        if browscap_read_file(browscap, &raw mut global_bdata, true_0 != 0) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_browscap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut bdata: *mut browser_data = &raw mut browscap_globals.activation_bdata;
    if (*bdata).filename[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '\0' as i32 {
        browscap_bdata_dtor(bdata, 0 as ::core::ffi::c_int != 0);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_browscap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    browscap_bdata_dtor(&raw mut global_bdata, 1 as ::core::ffi::c_int != 0);
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn browscap_get_minimum_length(mut entry: *const browscap_entry) -> size_t {
    let mut len: size_t = (*entry).prefix_len as size_t;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < BROWSCAP_NUM_CONTAINS {
        len = len.wrapping_add((*entry).contains_len[i as usize] as size_t);
        i += 1;
    }
    return len;
}
unsafe extern "C" fn browscap_match_string_wildcard(
    mut s: *const ::core::ffi::c_char,
    mut s_end: *const ::core::ffi::c_char,
    mut pattern: *const ::core::ffi::c_char,
    mut pattern_end: *const ::core::ffi::c_char,
) -> bool {
    let mut pattern_current: *const ::core::ffi::c_char = pattern;
    let mut s_current: *const ::core::ffi::c_char = s;
    let mut wildcard_pattern_restore_pos: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    let mut wildcard_s_restore_pos: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    while s_current < s_end {
        let mut pattern_char: ::core::ffi::c_char = *pattern_current;
        let mut s_char: ::core::ffi::c_char = *s_current;
        if pattern_char as ::core::ffi::c_int == '*' as i32 {
            pattern_current = pattern_current.offset(1);
            while pattern_current < pattern_end
                && *pattern_current as ::core::ffi::c_int == '*' as i32
            {
                pattern_current = pattern_current.offset(1);
            }
            if pattern_current == pattern_end {
                return true_0 != 0;
            }
            if *pattern_current as ::core::ffi::c_int != '?' as i32 {
                while s_current < s_end
                    && *s_current as ::core::ffi::c_int != *pattern_current as ::core::ffi::c_int
                {
                    s_current = s_current.offset(1);
                }
            }
            wildcard_pattern_restore_pos = pattern_current;
            wildcard_s_restore_pos = s_current;
        } else {
            if pattern_char as ::core::ffi::c_int == s_char as ::core::ffi::c_int
                || pattern_char as ::core::ffi::c_int == '?' as i32
            {
                pattern_current = pattern_current.offset(1);
                s_current = s_current.offset(1);
                if !(pattern_current == pattern_end) {
                    continue;
                }
                if s_current == s_end {
                    return true_0 != 0;
                }
            }
            if !wildcard_pattern_restore_pos.is_null() {
                pattern_current = wildcard_pattern_restore_pos;
                wildcard_s_restore_pos = wildcard_s_restore_pos.offset(1);
                s_current = wildcard_s_restore_pos;
            } else {
                return false_0 != 0;
            }
        }
    }
    while pattern_current < pattern_end && *pattern_current as ::core::ffi::c_int == '*' as i32 {
        pattern_current = pattern_current.offset(1);
    }
    return pattern_current == pattern_end;
}
unsafe extern "C" fn browser_reg_compare(
    mut entry: *mut browscap_entry,
    mut agent_name: *const zend_string,
    mut found_entry_ptr: *mut *mut browscap_entry,
    mut cached_prev_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut found_entry: *mut browscap_entry = *found_entry_ptr;
    let mut use_heap: bool = false;
    let mut pattern_lc: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut cur: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    use_heap = ((24 as size_t)
        .wrapping_add((*(*entry).pattern).len)
        .wrapping_add(1 as size_t)
        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    pattern_lc = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (24 as size_t)
                        .wrapping_add((*(*entry).pattern).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            } else {
                _emalloc_huge(
                    (24 as size_t)
                        .wrapping_add((*(*entry).pattern).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            _emalloc(
                (24 as size_t)
                    .wrapping_add((*(*entry).pattern).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((24 as size_t)
                .wrapping_add((*(*entry).pattern).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut zend_string;
    zend_gc_set_refcount(&raw mut (*pattern_lc).gc, 1 as uint32_t);
    (*pattern_lc).gc.u.type_info = GC_STRING as uint32_t;
    (*pattern_lc).h = 0 as zend_ulong;
    (*pattern_lc).len = (*(*entry).pattern).len;
    zend_str_tolower_copy(
        &raw mut (*pattern_lc).val as *mut ::core::ffi::c_char,
        &raw mut (*(*entry).pattern).val as *mut ::core::ffi::c_char,
        (*(*entry).pattern).len,
    );
    cur = (&raw const (*agent_name).val as *const ::core::ffi::c_char)
        .offset((*entry).prefix_len as ::core::ffi::c_int as isize);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < BROWSCAP_NUM_CONTAINS {
        if (*entry).contains_len[i as usize] as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            cur = zend_memnstr(
                cur,
                (&raw mut (*pattern_lc).val as *mut ::core::ffi::c_char)
                    .offset((*entry).contains_start[i as usize] as ::core::ffi::c_int as isize),
                (*entry).contains_len[i as usize] as size_t,
                (&raw const (*agent_name).val as *const ::core::ffi::c_char)
                    .offset((*agent_name).len as isize),
            );
            if cur.is_null() {
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(pattern_lc as *mut ::core::ffi::c_void);
                }
                return 0 as ::core::ffi::c_int;
            }
            cur = cur.offset((*entry).contains_len[i as usize] as ::core::ffi::c_int as isize);
        }
        i += 1;
    }
    if zend_string_equals(agent_name as *const zend_string, pattern_lc) {
        *found_entry_ptr = entry;
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(pattern_lc as *mut ::core::ffi::c_void);
        }
        return 1 as ::core::ffi::c_int;
    }
    if browscap_match_string_wildcard(
        (&raw const (*agent_name).val as *const ::core::ffi::c_char)
            .offset((*entry).prefix_len as ::core::ffi::c_int as isize),
        (&raw const (*agent_name).val as *const ::core::ffi::c_char)
            .offset((*agent_name).len as isize),
        (&raw mut (*pattern_lc).val as *mut ::core::ffi::c_char)
            .offset((*entry).prefix_len as ::core::ffi::c_int as isize),
        (&raw mut (*pattern_lc).val as *mut ::core::ffi::c_char).offset((*pattern_lc).len as isize),
    ) {
        let mut curr_len: size_t = (*entry).prefix_len as size_t;
        let mut current_match: *const zend_string = (*entry).pattern;
        let mut i_0: size_t = curr_len;
        while i_0 < (*current_match).len {
            match *(&raw const (*current_match).val as *const ::core::ffi::c_char)
                .offset(i_0 as isize) as ::core::ffi::c_int
            {
                63 | 42 => {}
                _ => {
                    curr_len = curr_len.wrapping_add(1);
                }
            }
            i_0 = i_0.wrapping_add(1);
        }
        if !found_entry.is_null() {
            if *cached_prev_len < curr_len {
                *found_entry_ptr = entry;
                *cached_prev_len = curr_len;
            }
        } else {
            *found_entry_ptr = entry;
            *cached_prev_len = curr_len;
        }
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(pattern_lc as *mut ::core::ffi::c_void);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_get_browser(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut agent_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lookup_browser_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut return_array: bool = 0 as ::core::ffi::c_int != 0;
    let mut bdata: *mut browser_data = ::core::ptr::null_mut::<browser_data>();
    let mut found_entry: *mut browscap_entry = ::core::ptr::null_mut::<browscap_entry>();
    let mut agent_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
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
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 11796148217846552555;
            } else {
                current_block_71 = 5783071609795492627;
            }
        } else {
            current_block_71 = 5783071609795492627;
        }
        match current_block_71 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut agent_name, 1 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 11796148217846552555;
                        } else {
                            current_block_71 = 14945149239039849694;
                        }
                    } else {
                        current_block_71 = 14945149239039849694;
                    }
                    match current_block_71 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut return_array,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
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
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if browscap_globals.activation_bdata.filename[0 as ::core::ffi::c_int as usize]
        as ::core::ffi::c_int
        != '\0' as i32
    {
        bdata = &raw mut browscap_globals.activation_bdata;
        if (*bdata).htab.is_null() {
            if browscap_read_file(
                &raw mut (*bdata).filename as *mut ::core::ffi::c_char,
                bdata,
                false_0 != 0,
            ) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    } else {
        if global_bdata.htab.is_null() {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"browscap ini directive not set\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        bdata = &raw mut global_bdata;
    }
    if agent_name.is_null() {
        let mut http_user_agent: *mut zval = ::core::ptr::null_mut::<zval>();
        if zval_get_type(
            (&raw mut core_globals.http_globals as *mut zval)
                .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
        ) as ::core::ffi::c_int
            == IS_ARRAY
            || zend_is_auto_global(
                *zend_known_strings
                    .offset(ZEND_STR_AUTOGLOBAL_SERVER as ::core::ffi::c_int as isize)
                    as *mut zend_string,
            ) as ::core::ffi::c_int
                != 0
        {
            http_user_agent = zend_hash_str_find(
                core_globals.http_globals[3 as ::core::ffi::c_int as usize]
                    .value
                    .arr,
                b"HTTP_USER_AGENT\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
        }
        if http_user_agent.is_null() {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"HTTP_USER_AGENT variable is not set, cannot determine user agent name\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        agent_name = (*http_user_agent).value.str_0 as *mut zend_string;
    }
    lookup_browser_name = zend_string_tolower(agent_name);
    found_entry = zend_hash_find_ptr((*bdata).htab, lookup_browser_name as *mut zend_string)
        as *mut browscap_entry;
    if found_entry.is_null() {
        let mut entry: *mut browscap_entry = ::core::ptr::null_mut::<browscap_entry>();
        let mut cached_prev_len: size_t = 0 as size_t;
        let mut __ht: *const HashTable = (*bdata).htab;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                entry = (*_z).value.ptr as *mut browscap_entry;
                if !((*lookup_browser_name).len < browscap_get_minimum_length(entry)) {
                    let mut prefix_matches: bool = true_0 != 0;
                    let mut i: size_t = 0 as size_t;
                    while i < (*entry).prefix_len as size_t {
                        if *(&raw mut (*lookup_browser_name).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_int
                            != zend_tolower_map[*(&raw mut (*(*entry).pattern).val
                                as *mut ::core::ffi::c_char)
                                .offset(i as isize)
                                as ::core::ffi::c_uchar
                                as usize] as ::core::ffi::c_int
                        {
                            prefix_matches = false_0 != 0;
                            break;
                        } else {
                            i = i.wrapping_add(1);
                        }
                    }
                    if prefix_matches {
                        if browser_reg_compare(
                            entry,
                            lookup_browser_name,
                            &raw mut found_entry,
                            &raw mut cached_prev_len,
                        ) != 0
                        {
                            break;
                        }
                    }
                }
            }
            _p = _p.offset(1);
        }
        if found_entry.is_null() {
            found_entry = zend_hash_str_find_ptr(
                (*bdata).htab,
                DEFAULT_SECTION_NAME.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut browscap_entry;
            if found_entry.is_null() {
                zend_string_release_ex(lookup_browser_name as *mut zend_string, false_0 != 0);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    }
    zend_string_release_ex(lookup_browser_name as *mut zend_string, false_0 != 0);
    agent_ht = browscap_entry_to_array(bdata, found_entry);
    if return_array {
        let mut __arr_1: *mut zend_array = agent_ht as *mut zend_array;
        let mut __z_1: *mut zval = return_value;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        object_and_properties_init(
            return_value,
            zend_standard_class_def as *mut zend_class_entry,
            agent_ht,
        );
    }
    let mut target_ht: *mut HashTable = if return_array as ::core::ffi::c_int != 0 {
        (*return_value).value.arr as *mut HashTable
    } else {
        (*(*(*return_value).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")(
            (*return_value).value.obj as *mut zend_object
        )
    };
    while !(*found_entry).parent.is_null() {
        found_entry = zend_hash_find_ptr((*bdata).htab, (*found_entry).parent as *mut zend_string)
            as *mut browscap_entry;
        if found_entry.is_null() {
            break;
        }
        browscap_entry_add_kv_to_existing_array(bdata, found_entry, target_ht);
    }
}
pub const ZEND_INI_SCANNER_RAW: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PHP_INI_STAGE_STARTUP: ::core::ffi::c_int = ZEND_INI_STAGE_STARTUP;
pub const PHP_INI_STAGE_ACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
