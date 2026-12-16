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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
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
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn make_digest_ex(
        md5str: *mut ::core::ffi::c_char,
        digest: *const ::core::ffi::c_uchar,
        len: size_t,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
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
pub type zend_off_t = int64_t;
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
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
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
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}

// Hand-written bitfield accessors (round 11): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA1_CTX {
    pub state: [uint32_t; 5],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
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
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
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
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || !(*dest).is_null()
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
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
#[no_mangle]
pub unsafe extern "C" fn make_sha1_digest(
    mut sha1str: *mut ::core::ffi::c_char,
    mut digest: *const ::core::ffi::c_uchar,
) {
    make_digest_ex(sha1str, digest, 20 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn zif_sha1(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut raw_output: bool = 0 as ::core::ffi::c_int != 0;
    let mut context: PHP_SHA1_CTX = PHP_SHA1_CTX {
        state: [0; 5],
        count: [0; 2],
        buffer: [0; 64],
    };
    let mut digest: [::core::ffi::c_uchar; 20] = [0; 20];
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
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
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
                current_block_71 = 17020603795727957434;
            } else {
                current_block_71 = 12147880666119273379;
            }
        } else {
            current_block_71 = 12147880666119273379;
        }
        match current_block_71 {
            17020603795727957434 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut arg, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17020603795727957434;
                        } else {
                            current_block_71 = 13678349939556791712;
                        }
                    } else {
                        current_block_71 = 13678349939556791712;
                    }
                    match current_block_71 {
                        17020603795727957434 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut raw_output,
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
    PHP_SHA1InitArgs(&raw mut context, ::core::ptr::null_mut::<HashTable>());
    PHP_SHA1Update(
        &raw mut context,
        &raw mut (*arg).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        (*arg).len,
    );
    PHP_SHA1Final(
        &raw mut digest as *mut ::core::ffi::c_uchar,
        &raw mut context,
    );
    if raw_output {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut digest as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            20 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string =
            zend_string_alloc(40 as size_t, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        make_digest_ex(
            &raw mut (*(*return_value).value.str_0).val as *mut ::core::ffi::c_char,
            &raw mut digest as *mut ::core::ffi::c_uchar,
            20 as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_sha1_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_len: size_t = 0;
    let mut raw_output: bool = 0 as ::core::ffi::c_int != 0;
    let mut buf: [::core::ffi::c_uchar; 1024] = [0; 1024];
    let mut digest: [::core::ffi::c_uchar; 20] = [0; 20];
    let mut context: PHP_SHA1_CTX = PHP_SHA1_CTX {
        state: [0; 5],
        count: [0; 2],
        buffer: [0; 64],
    };
    let mut n: ssize_t = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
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
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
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
                    &raw mut arg,
                    &raw mut arg_len,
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
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut raw_output,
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
    stream = _php_stream_open_wrapper_ex(
        arg,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if stream.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    PHP_SHA1InitArgs(&raw mut context, ::core::ptr::null_mut::<HashTable>());
    loop {
        n = _php_stream_read(
            stream,
            &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_uchar; 1024]>() as size_t,
        );
        if !(n > 0 as ssize_t) {
            break;
        }
        PHP_SHA1Update(
            &raw mut context,
            &raw mut buf as *mut ::core::ffi::c_uchar,
            n as size_t,
        );
    }
    let mut failed: bool = n < 0 as ssize_t || !_php_stream_eof(stream);
    PHP_SHA1Final(
        &raw mut digest as *mut ::core::ffi::c_uchar,
        &raw mut context,
    );
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    if failed {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if raw_output {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut digest as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_char,
            20 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string =
            zend_string_alloc(40 as size_t, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        make_digest_ex(
            &raw mut (*(*return_value).value.str_0).val as *mut ::core::ffi::c_char,
            &raw mut digest as *mut ::core::ffi::c_uchar,
            20 as size_t,
        );
    };
}
static mut PADDING: [::core::ffi::c_uchar; 64] = [
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA1InitArgs(
    mut context: *mut PHP_SHA1_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x67452301 as uint32_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xefcdab89 as ::core::ffi::c_uint as uint32_t;
    (*context).state[2 as ::core::ffi::c_int as usize] =
        0x98badcfe as ::core::ffi::c_uint as uint32_t;
    (*context).state[3 as ::core::ffi::c_int as usize] = 0x10325476 as uint32_t;
    (*context).state[4 as ::core::ffi::c_int as usize] =
        0xc3d2e1f0 as ::core::ffi::c_uint as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA1Update(
    mut context: *mut PHP_SHA1_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut inputLen: size_t,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut partLen: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    (*context).count[0 as ::core::ffi::c_int as usize] = (*context).count
        [0 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen as uint32_t) << 3 as ::core::ffi::c_int);
    if (*context).count[0 as ::core::ffi::c_int as usize]
        < (inputLen as uint32_t) << 3 as ::core::ffi::c_int
    {
        (*context).count[1 as ::core::ffi::c_int as usize] =
            (*context).count[1 as ::core::ffi::c_int as usize].wrapping_add(1);
    }
    (*context).count[1 as ::core::ffi::c_int as usize] = (*context).count
        [1 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen >> 29 as ::core::ffi::c_int) as uint32_t);
    partLen = (64 as ::core::ffi::c_uint).wrapping_sub(index);
    if inputLen >= partLen as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            partLen as size_t,
        );
        SHA1Transform(
            &raw mut (*context).state as *mut uint32_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(63 as size_t) < inputLen {
            SHA1Transform(
                &raw mut (*context).state as *mut uint32_t,
                input.offset(i as isize) as *const ::core::ffi::c_uchar,
            );
            i = i.wrapping_add(64 as size_t);
        }
        index = 0 as ::core::ffi::c_uint;
    } else {
        i = 0 as size_t;
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
            as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input.offset(i as isize) as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        inputLen.wrapping_sub(i),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA1Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA1_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 8] = [0; 8];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    bits[7 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[6 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[5 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[4 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[3 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[2 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[1 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[0 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    padLen = if index < 56 as ::core::ffi::c_uint {
        (56 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (120 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_SHA1Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_SHA1Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        8 as size_t,
    );
    SHA1Encode(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint32_t,
        20 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_SHA1_CTX>() as size_t,
    );
}
unsafe extern "C" fn SHA1Transform(
    mut state: *mut uint32_t,
    mut block: *const ::core::ffi::c_uchar,
) {
    let mut a: uint32_t = *state.offset(0 as ::core::ffi::c_int as isize);
    let mut b: uint32_t = *state.offset(1 as ::core::ffi::c_int as isize);
    let mut c: uint32_t = *state.offset(2 as ::core::ffi::c_int as isize);
    let mut d: uint32_t = *state.offset(3 as ::core::ffi::c_int as isize);
    let mut e: uint32_t = *state.offset(4 as ::core::ffi::c_int as isize);
    let mut x: [uint32_t; 16] = [0; 16];
    let mut tmp: uint32_t = 0;
    SHA1Decode(
        &raw mut x as *mut uint32_t,
        block as *const ::core::ffi::c_uchar,
        64 as ::core::ffi::c_uint,
    );
    e = e.wrapping_add(
        (d ^ b & (c ^ d))
            .wrapping_add(x[0 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (c ^ a & (b ^ c))
            .wrapping_add(x[1 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (b ^ e & (a ^ b))
            .wrapping_add(x[2 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (a ^ d & (e ^ a))
            .wrapping_add(x[3 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (e ^ c & (d ^ e))
            .wrapping_add(x[4 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (d ^ b & (c ^ d))
            .wrapping_add(x[5 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (c ^ a & (b ^ c))
            .wrapping_add(x[6 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (b ^ e & (a ^ b))
            .wrapping_add(x[7 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (a ^ d & (e ^ a))
            .wrapping_add(x[8 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (e ^ c & (d ^ e))
            .wrapping_add(x[9 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (d ^ b & (c ^ d))
            .wrapping_add(x[10 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (c ^ a & (b ^ c))
            .wrapping_add(x[11 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (b ^ e & (a ^ b))
            .wrapping_add(x[12 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (a ^ d & (e ^ a))
            .wrapping_add(x[13 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (e ^ c & (d ^ e))
            .wrapping_add(x[14 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (d ^ b & (c ^ d))
            .wrapping_add(x[15 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(16 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(16 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(16 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(16 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(16 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (c ^ a & (b ^ c))
            .wrapping_add(x[(16 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(17 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(17 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(17 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(17 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(17 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (b ^ e & (a ^ b))
            .wrapping_add(x[(17 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(18 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(18 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(18 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(18 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(18 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (a ^ d & (e ^ a))
            .wrapping_add(x[(18 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(19 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(19 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(19 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(19 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(19 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (e ^ c & (d ^ e))
            .wrapping_add(x[(19 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x5a827999 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(20 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(20 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(20 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(20 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(20 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(20 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(21 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(21 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(21 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(21 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(21 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(21 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(22 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(22 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(22 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(22 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(22 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(22 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(23 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(23 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(23 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(23 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(23 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(23 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(24 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(24 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(24 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(24 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(24 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(24 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(25 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(25 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(25 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(25 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(25 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(25 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(26 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(26 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(26 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(26 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(26 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(26 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(27 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(27 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(27 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(27 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(27 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(27 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(28 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(28 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(28 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(28 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(28 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(28 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(29 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(29 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(29 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(29 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(29 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(29 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(30 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(30 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(30 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(30 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(30 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(30 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(31 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(31 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(31 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(31 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(31 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(31 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(32 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(32 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(32 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(32 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(32 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(33 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(33 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(33 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(33 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(33 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(33 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(34 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(34 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(34 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(34 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(34 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(34 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(35 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(35 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(35 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(35 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(35 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(35 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(36 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(36 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(36 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(36 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(36 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(36 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(37 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(37 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(37 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(37 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(37 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(37 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(38 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(38 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(38 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(38 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(38 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(38 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(39 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(39 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(39 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(39 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(39 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(39 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x6ed9eba1 as ::core::ffi::c_int as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(40 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(40 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(40 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(40 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(40 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b & c | d & (b | c))
            .wrapping_add(x[(40 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(41 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(41 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(41 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(41 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(41 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a & b | c & (a | b))
            .wrapping_add(x[(41 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(42 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(42 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(42 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(42 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(42 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e & a | b & (e | a))
            .wrapping_add(x[(42 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(43 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(43 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(43 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(43 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(43 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d & e | a & (d | e))
            .wrapping_add(x[(43 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(44 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(44 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(44 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(44 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(44 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c & d | e & (c | d))
            .wrapping_add(x[(44 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(45 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(45 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(45 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(45 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(45 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b & c | d & (b | c))
            .wrapping_add(x[(45 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(46 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(46 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(46 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(46 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(46 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a & b | c & (a | b))
            .wrapping_add(x[(46 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(47 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(47 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(47 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(47 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(47 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e & a | b & (e | a))
            .wrapping_add(x[(47 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(48 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(48 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(48 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(48 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(48 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d & e | a & (d | e))
            .wrapping_add(x[(48 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(49 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(49 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(49 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(49 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(49 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c & d | e & (c | d))
            .wrapping_add(x[(49 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(50 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(50 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(50 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(50 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(50 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b & c | d & (b | c))
            .wrapping_add(x[(50 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(51 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(51 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(51 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(51 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(51 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a & b | c & (a | b))
            .wrapping_add(x[(51 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(52 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(52 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(52 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(52 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(52 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e & a | b & (e | a))
            .wrapping_add(x[(52 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(53 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(53 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(53 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(53 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(53 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d & e | a & (d | e))
            .wrapping_add(x[(53 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(54 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(54 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(54 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(54 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(54 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c & d | e & (c | d))
            .wrapping_add(x[(54 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(55 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(55 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(55 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(55 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(55 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b & c | d & (b | c))
            .wrapping_add(x[(55 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(56 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(56 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(56 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(56 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(56 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a & b | c & (a | b))
            .wrapping_add(x[(56 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(57 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(57 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(57 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(57 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(57 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e & a | b & (e | a))
            .wrapping_add(x[(57 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(58 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(58 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(58 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(58 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(58 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d & e | a & (d | e))
            .wrapping_add(x[(58 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(59 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(59 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(59 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(59 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(59 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c & d | e & (c | d))
            .wrapping_add(x[(59 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0x8f1bbcdc as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(60 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(60 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(60 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(60 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(60 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(60 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(61 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(61 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(61 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(61 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(61 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(61 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(62 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(62 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(62 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(62 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(62 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(62 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(63 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(63 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(63 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(63 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(63 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(63 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(64 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(64 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(64 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(65 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(65 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(65 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(65 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(65 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(65 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(66 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(66 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(66 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(66 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(66 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(66 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(67 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(67 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(67 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(67 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(67 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(67 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(68 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(68 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(68 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(69 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(69 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(69 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(69 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(69 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(69 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(70 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(70 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(70 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(70 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(70 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(70 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(71 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(71 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(71 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(71 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(71 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(71 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(72 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(72 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(72 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(72 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(72 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(72 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(73 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(73 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(73 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(73 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(73 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(73 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(74 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(74 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(74 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(74 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(74 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(74 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(75 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(75 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(75 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(75 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(75 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    e = e.wrapping_add(
        (b ^ c ^ d)
            .wrapping_add(x[(75 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    e = e.wrapping_add(
        a << 5 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    b = b << 30 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(76 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(76 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(76 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(76 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(76 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    d = d.wrapping_add(
        (a ^ b ^ c)
            .wrapping_add(x[(76 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    d = d.wrapping_add(
        e << 5 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    a = a << 30 as ::core::ffi::c_int | a >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(77 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(77 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(77 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(77 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(77 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    c = c.wrapping_add(
        (e ^ a ^ b)
            .wrapping_add(x[(77 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    c = c.wrapping_add(
        d << 5 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    e = e << 30 as ::core::ffi::c_int | e >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(78 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(78 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(78 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(78 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(78 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    b = b.wrapping_add(
        (d ^ e ^ a)
            .wrapping_add(x[(78 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    b = b.wrapping_add(
        c << 5 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    d = d << 30 as ::core::ffi::c_int | d >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    tmp = x
        [(79 as ::core::ffi::c_int - 3 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize]
        ^ x[(79 as ::core::ffi::c_int - 8 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(79 as ::core::ffi::c_int - 14 as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
            as usize]
        ^ x[(79 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize];
    x[(79 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize] =
        tmp << 1 as ::core::ffi::c_int | tmp >> 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    a = a.wrapping_add(
        (c ^ d ^ e)
            .wrapping_add(x[(79 as ::core::ffi::c_int & 15 as ::core::ffi::c_int) as usize])
            .wrapping_add(0xca62c1d6 as ::core::ffi::c_uint as uint32_t),
    );
    a = a.wrapping_add(
        b << 5 as ::core::ffi::c_int | b >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int,
    );
    c = c << 30 as ::core::ffi::c_int | c >> 32 as ::core::ffi::c_int - 30 as ::core::ffi::c_int;
    let ref mut fresh0 = *state.offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = (*fresh0).wrapping_add(a);
    let ref mut fresh1 = *state.offset(1 as ::core::ffi::c_int as isize);
    *fresh1 = (*fresh1).wrapping_add(b);
    let ref mut fresh2 = *state.offset(2 as ::core::ffi::c_int as isize);
    *fresh2 = (*fresh2).wrapping_add(c);
    let ref mut fresh3 = *state.offset(3 as ::core::ffi::c_int as isize);
    *fresh3 = (*fresh3).wrapping_add(d);
    let ref mut fresh4 = *state.offset(4 as ::core::ffi::c_int as isize);
    *fresh4 = (*fresh4).wrapping_add(e);
    explicit_bzero(
        &raw mut x as *mut uint32_t as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 16]>() as size_t,
    );
}
unsafe extern "C" fn SHA1Encode(
    mut output: *mut ::core::ffi::c_uchar,
    mut input: *mut uint32_t,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(j as isize) = (*input.offset(i as isize) >> 24 as ::core::ffi::c_int
            & 0xff as uint32_t) as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) & 0xff as uint32_t) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
unsafe extern "C" fn SHA1Decode(
    mut output: *mut uint32_t,
    mut input: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(i as isize) =
            *input.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) as uint32_t
                | (*input.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) as uint32_t)
                    << 16 as ::core::ffi::c_int
                | (*input.offset(j as isize) as uint32_t) << 24 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
