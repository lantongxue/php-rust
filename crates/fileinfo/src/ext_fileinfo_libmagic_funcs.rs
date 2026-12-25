// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _pcre_cache_entry {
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn pcre_get_compiled_regex_cache_ex(
        regex: *mut zend_string,
        locale_aware: bool,
    ) -> *mut pcre_cache_entry;
    fn php_pcre_replace_impl(
        pce: *mut pcre_cache_entry,
        subject_str: *mut zend_string,
        subject: *const ::core::ffi::c_char,
        subject_len: size_t,
        replace_str: *mut zend_string,
        limit: size_t,
        replace_count: *mut size_t,
    ) -> *mut zend_string;
    fn convert_libmagic_pattern(
        val: *const ::core::ffi::c_char,
        len: size_t,
        options: uint32_t,
    ) -> *mut zend_string;
    fn file_trycdf(_: *mut magic_set, _: *const buffer) -> ::core::ffi::c_int;
    fn file_ascmagic(
        _: *mut magic_set,
        _: *const buffer,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn file_encoding(
        _: *mut magic_set,
        _: *const buffer,
        _: *mut *mut file_unichar_t,
        _: *mut size_t,
        _: *mut *const ::core::ffi::c_char,
        _: *mut *const ::core::ffi::c_char,
        _: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn file_is_json(_: *mut magic_set, _: *const buffer) -> ::core::ffi::c_int;
    fn file_is_csv(
        _: *mut magic_set,
        _: *const buffer,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn file_is_simh(_: *mut magic_set, _: *const buffer) -> ::core::ffi::c_int;
    fn file_is_tar(_: *mut magic_set, _: *const buffer) -> ::core::ffi::c_int;
    fn file_softmagic(
        _: *mut magic_set,
        _: *const buffer,
        _: *mut uint16_t,
        _: *mut uint16_t,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn buffer_init(
        _: *mut buffer,
        _: ::core::ffi::c_int,
        _: *const zend_stat_t,
        _: *const ::core::ffi::c_void,
        _: size_t,
    );
    fn buffer_fini(_: *mut buffer);
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type mode_t = __mode_t;
pub type ssize_t = isize;
pub type int32_t = __int32_t;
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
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
// Hand-written bitfield accessors (round 514, after round 504): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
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
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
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
pub type pcre_cache_entry = _pcre_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct buffer {
    pub fd: ::core::ffi::c_int,
    pub st: zend_stat_t,
    pub fbuf: *const ::core::ffi::c_void,
    pub flen: size_t,
    pub eoff: zend_off_t,
    pub ebuf: *mut ::core::ffi::c_void,
    pub elen: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union VALUETYPE {
    pub b: uint8_t,
    pub h: uint16_t,
    pub l: uint32_t,
    pub q: uint64_t,
    pub hs: [uint8_t; 2],
    pub hl: [uint8_t; 4],
    pub hq: [uint8_t; 8],
    pub s: [::core::ffi::c_char; 128],
    pub us: [::core::ffi::c_uchar; 128],
    pub guid: [uint64_t; 2],
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic {
    pub cont_level: uint16_t,
    pub flag: uint8_t,
    pub factor: uint8_t,
    pub reln: uint8_t,
    pub vallen: uint8_t,
    pub type_0: uint8_t,
    pub in_type: uint8_t,
    pub in_op: uint8_t,
    pub mask_op: uint8_t,
    pub cond: uint8_t,
    pub factor_op: uint8_t,
    pub offset: int32_t,
    pub in_offset: int32_t,
    pub lineno: uint32_t,
    pub _u: C2RustUnnamed_16,
    pub value: VALUETYPE,
    pub desc: [::core::ffi::c_char; 64],
    pub mimetype: [::core::ffi::c_char; 80],
    pub apple: [::core::ffi::c_char; 8],
    pub ext: [::core::ffi::c_char; 120],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _mask: uint64_t,
    pub _s: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _count: uint32_t,
    pub _flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mlist {
    pub magic: *mut magic,
    pub nmagic: size_t,
    pub map: *mut ::core::ffi::c_void,
    pub next: *mut mlist,
    pub prev: *mut mlist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct level_info {
    pub off: int32_t,
    pub got_match: ::core::ffi::c_int,
    pub last_match: ::core::ffi::c_int,
    pub last_cond: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cont {
    pub len: size_t,
    pub li: *mut level_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic_set {
    pub mlist: [*mut mlist; 2],
    pub c: cont,
    pub o: out,
    pub offset: uint32_t,
    pub eoffset: uint32_t,
    pub error: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub event_flags: ::core::ffi::c_int,
    pub file: *const ::core::ffi::c_char,
    pub line: size_t,
    pub mode: mode_t,
    pub magwarn: uint16_t,
    pub search: C2RustUnnamed_18,
    pub ms_value: VALUETYPE,
    pub indir_max: uint16_t,
    pub name_max: uint16_t,
    pub elf_shnum_max: uint16_t,
    pub elf_phnum_max: uint16_t,
    pub elf_notes_max: uint16_t,
    pub regex_max: uint16_t,
    pub magwarn_max: uint16_t,
    pub bytes_max: size_t,
    pub encoding_max: size_t,
    pub elf_shsize_max: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub s: *const ::core::ffi::c_char,
    pub s_len: size_t,
    pub offset: size_t,
    pub rm_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct out {
    pub buf: *mut ::core::ffi::c_char,
    pub blen: size_t,
    pub pbuf: *mut ::core::ffi::c_char,
}
pub type file_unichar_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct guid {
    pub data1: uint32_t,
    pub data2: uint16_t,
    pub data3: uint16_t,
    pub data4: [uint8_t; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct file_pushbuf_t {
    pub buf: *mut ::core::ffi::c_char,
    pub blen: size_t,
    pub offset: uint32_t,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
pub const PCRE2_MULTILINE: ::core::ffi::c_uint = 0x400 as ::core::ffi::c_uint;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BINTEST: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const COND_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EVENT_HAD_ERR: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [::core::ffi::c_char; 62],
    >(*b"@(#)$File: funcs.c,v 1.142 2023/07/30 14:41:14 christos Exp $\0")
};
#[no_mangle]
pub unsafe extern "C" fn file_copystr(
    mut buf: *mut ::core::ffi::c_char,
    mut blen: size_t,
    mut width: size_t,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::value_is_zero(blen) {
        return buf;
    }
    if width >= blen {
        width = blen.wrapping_sub(1 as size_t);
    }
    memcpy(buf as *mut ::core::ffi::c_void, str as *const ::core::ffi::c_void, width);
    *buf.offset(width as isize) = '\0' as i32 as ::core::ffi::c_char;
    return buf;
}
unsafe extern "C" fn file_clearbuf(mut ms: *mut magic_set) {
    _efree((*ms).o.buf as *mut ::core::ffi::c_void);
    (*ms).o.buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*ms).o.blen = 0 as size_t;
}
unsafe extern "C" fn file_checkfield(
    mut msg: *mut ::core::ffi::c_char,
    mut mlen: size_t,
    mut what: *const ::core::ffi::c_char,
    mut pp: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut p: *const ::core::ffi::c_char = *pp;
    let mut fw: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
        && *(*__ctype_b_loc())
            .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        let fresh0 = p;
        p = p.offset(1);
        fw = fw * 10 as ::core::ffi::c_int
            + (*fresh0 as ::core::ffi::c_int - '0' as i32);
    }
    *pp = p;
    if fw < 1024 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(msg.is_null()) {
        ap_php_snprintf(
            msg,
            mlen,
            b"field %s too large: %d\0" as *const u8 as *const ::core::ffi::c_char,
            what,
            fw,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_checkfmt(
    mut msg: *mut ::core::ffi::c_char,
    mut mlen: size_t,
    mut fmt: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    p = fmt;
    while *p != 0 {
        if !(*p as ::core::ffi::c_int != '%' as i32) {
            p = p.offset(1);
            if !(*p as ::core::ffi::c_int == '%' as i32) {
                while !strchr(
                        b"#0.'+- \0" as *const u8 as *const ::core::ffi::c_char,
                        *p as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    p = p.offset(1);
                }
                if *p as ::core::ffi::c_int == '*' as i32 {
                    if php_zend_type_core::ptr_is_present(msg.is_null()) {
                        ap_php_snprintf(
                            msg,
                            mlen,
                            b"* not allowed in format\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return -(1 as ::core::ffi::c_int);
                }
                if file_checkfield(
                    msg,
                    mlen,
                    b"width\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut p,
                ) == 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if *p as ::core::ffi::c_int == '.' as i32 {
                    p = p.offset(1);
                    if file_checkfield(
                        msg,
                        mlen,
                        b"precision\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut p,
                    ) == 0
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                if *(*__ctype_b_loc())
                    .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                {
                    if php_zend_type_core::ptr_is_present(msg.is_null()) {
                        ap_php_snprintf(
                            msg,
                            mlen,
                            b"bad format char: %c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *p as ::core::ffi::c_int,
                        );
                    }
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        p = p.offset(1);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_vprintf(
    mut ms: *mut magic_set,
    mut fmt: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tbuf: [::core::ffi::c_char; 1024] = [0; 1024];
    if php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
        return 0 as ::core::ffi::c_int;
    }
    if file_checkfmt(
        &raw mut tbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        fmt,
    ) != 0
    {
        file_clearbuf(ms);
        file_error(
            ms,
            0 as ::core::ffi::c_int,
            b"Bad magic format `%s' (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            fmt,
            &raw mut tbuf as *mut ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    len = zend_vspprintf(&raw mut buf, 0 as size_t, fmt, ap);
    if len > 1024 as size_t
        || len.wrapping_add((*ms).o.blen)
            > (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t
    {
        let mut blen: size_t = (*ms).o.blen;
        if php_zend_type_core::ptr_is_present(buf.is_null()) {
            _efree(buf as *mut ::core::ffi::c_void);
        }
        file_clearbuf(ms);
        file_error(
            ms,
            0 as ::core::ffi::c_int,
            b"Output buffer space exceeded %zu+%zu\0" as *const u8
                as *const ::core::ffi::c_char,
            len,
            blen,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*ms).o.buf.is_null()) {
        len = zend_spprintf(
            &raw mut newstr,
            0 as size_t,
            b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*ms).o.buf,
            buf,
        );
        _efree(buf as *mut ::core::ffi::c_void);
        _efree((*ms).o.buf as *mut ::core::ffi::c_void);
        buf = newstr;
    }
    (*ms).o.buf = buf;
    (*ms).o.blen = len;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_printf(
    mut ms: *mut magic_set,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut rv: ::core::ffi::c_int = 0;
    let mut ap: ::core::ffi::VaList<'_>;
    ap = args.clone();
    rv = file_vprintf(ms, fmt, ap.clone());
    return rv;
}
unsafe extern "C" fn file_error_core(
    mut ms: *mut magic_set,
    mut error: ::core::ffi::c_int,
    mut f: *const ::core::ffi::c_char,
    mut va: ::core::ffi::VaList,
    mut lineno: size_t,
) {
    if php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
        return;
    }
    if php_zend_type_core::value_is_nonzero(lineno) {
        file_clearbuf(ms);
        file_printf(
            ms,
            b"line %zu:\0" as *const u8 as *const ::core::ffi::c_char,
            lineno,
        );
    }
    if php_zend_type_core::ptr_is_present((*ms).o.buf.is_null()) && *(*ms).o.buf as ::core::ffi::c_int != 0 {
        file_printf(ms, b" \0" as *const u8 as *const ::core::ffi::c_char);
    }
    file_vprintf(ms, f, va);
    if error > 0 as ::core::ffi::c_int {
        file_printf(
            ms,
            b" (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(error),
        );
    }
    (*ms).event_flags |= EVENT_HAD_ERR;
    (*ms).error = error;
}
#[no_mangle]
pub unsafe extern "C" fn file_error(
    mut ms: *mut magic_set,
    mut error: ::core::ffi::c_int,
    mut f: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    file_error_core(ms, error, f, va.clone(), 0 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn file_magerror(
    mut ms: *mut magic_set,
    mut f: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    file_error_core(ms, 0 as ::core::ffi::c_int, f, va.clone(), (*ms).line);
}
#[no_mangle]
pub unsafe extern "C" fn file_oomem(mut ms: *mut magic_set, mut len: size_t) {
    file_error(
        ms,
        *__errno_location(),
        b"cannot allocate %zu bytes\0" as *const u8 as *const ::core::ffi::c_char,
        len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn file_badseek(mut ms: *mut magic_set) {
    file_error(
        ms,
        *__errno_location(),
        b"error seeking\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn file_badread(mut ms: *mut magic_set) {
    file_error(
        ms,
        *__errno_location(),
        b"error reading\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
pub const FILE_SEPARATOR: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"\n- \0")
};
#[no_mangle]
pub unsafe extern "C" fn file_separator(mut ms: *mut magic_set) -> ::core::ffi::c_int {
    return file_printf(ms, FILE_SEPARATOR.as_ptr());
}
unsafe extern "C" fn trim_separator(mut ms: *mut magic_set) {
    let mut l: size_t = 0;
    if php_zend_type_core::ptr_is_absent((*ms).o.buf.is_null()) {
        return;
    }
    l = strlen((*ms).o.buf);
    if l < ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize {
        return;
    }
    l = (l as ::core::ffi::c_ulong)
        .wrapping_sub(
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if strcmp((*ms).o.buf.offset(l as isize), FILE_SEPARATOR.as_ptr())
        != 0 as ::core::ffi::c_int
    {
        return;
    }
    *(*ms).o.buf.offset(l as isize) = '\0' as i32 as ::core::ffi::c_char;
}
unsafe extern "C" fn checkdone(
    mut ms: *mut magic_set,
    mut rv: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_CONTINUE) {
        return 1 as ::core::ffi::c_int;
    }
    if file_separator(ms) == -(1 as ::core::ffi::c_int) {
        *rv = -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_default(
    mut ms: *mut magic_set,
    mut nb: size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME) {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE)
            && file_printf(
                ms,
                b"application/%s\0" as *const u8 as *const ::core::ffi::c_char,
                (if php_zend_type_core::value_is_nonzero(nb) {
                    b"octet-stream\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"x-empty\0" as *const u8 as *const ::core::ffi::c_char
                }),
            ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_APPLE) {
        if file_printf(ms, b"UNKNUNKN\0" as *const u8 as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_EXTENSION) {
        if file_printf(ms, b"???\0" as *const u8 as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_buffer(
    mut ms: *mut magic_set,
    mut stream: *mut php_stream,
    mut st: *mut zend_stat_t,
    mut inname: *const ::core::ffi::c_char,
    mut buf: *const ::core::ffi::c_void,
    mut nb: size_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut m: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut rv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut looks_text: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut code: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut code_mime: *const ::core::ffi::c_char = b"binary\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut def: *const ::core::ffi::c_char = b"data\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut ftype: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut rbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut b: buffer = buffer {
        fd: 0,
        st: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
        fbuf: ::core::ptr::null::<::core::ffi::c_void>(),
        flen: 0,
        eoff: 0,
        ebuf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        elen: 0,
    };
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut _fd: ::core::ffi::c_int = 0;
        let mut _ret: ::core::ffi::c_int = _php_stream_cast(
            stream,
            1 as ::core::ffi::c_int,
            &raw mut _fd as *mut *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        if SUCCESS as ::core::ffi::c_int == _ret {
            fd = _fd;
        }
    }
    buffer_init(&raw mut b, fd, st, buf, nb);
    (*ms).mode = b.st.st_mode as mode_t;
    if php_zend_type_core::value_is_zero(nb) {
        def = b"empty\0" as *const u8 as *const ::core::ffi::c_char;
        current_block = 9318044637163074614;
    } else if php_zend_type_core::value_is_one(nb) {
        def = b"very short file (no magic)\0" as *const u8 as *const ::core::ffi::c_char;
        current_block = 9318044637163074614;
    } else {
        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_ENCODING) {
            looks_text = file_encoding(
                ms,
                &raw mut b,
                ::core::ptr::null_mut::<*mut file_unichar_t>(),
                ::core::ptr::null_mut::<size_t>(),
                &raw mut code,
                &raw mut code_mime,
                &raw mut ftype,
            );
        }
        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_TAR) {
            m = file_is_tar(ms, &raw mut b);
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                fprintf(
                    stderr,
                    b"[try tar %d]\n\0" as *const u8 as *const ::core::ffi::c_char,
                    m,
                );
            }
            if php_zend_type_core::value_is_nonzero(m) {
                if checkdone(ms, &raw mut rv) != 0 {
                    current_block = 1741198370269048870;
                } else {
                    current_block = 5783071609795492627;
                }
            } else {
                current_block = 5783071609795492627;
            }
        } else {
            current_block = 5783071609795492627;
        }
        match current_block {
            1741198370269048870 => {}
            _ => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_JSON) {
                    m = file_is_json(ms, &raw mut b);
                    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                        fprintf(
                            stderr,
                            b"[try json %d]\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            m,
                        );
                    }
                    if php_zend_type_core::value_is_nonzero(m) {
                        if checkdone(ms, &raw mut rv) != 0 {
                            current_block = 1741198370269048870;
                        } else {
                            current_block = 13550086250199790493;
                        }
                    } else {
                        current_block = 13550086250199790493;
                    }
                } else {
                    current_block = 13550086250199790493;
                }
                match current_block {
                    1741198370269048870 => {}
                    _ => {
                        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_CSV) {
                            m = file_is_csv(ms, &raw mut b, looks_text, code);
                            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                fprintf(
                                    stderr,
                                    b"[try csv %d]\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    m,
                                );
                            }
                            if php_zend_type_core::value_is_nonzero(m) {
                                if checkdone(ms, &raw mut rv) != 0 {
                                    current_block = 1741198370269048870;
                                } else {
                                    current_block = 1118134448028020070;
                                }
                            } else {
                                current_block = 1118134448028020070;
                            }
                        } else {
                            current_block = 1118134448028020070;
                        }
                        match current_block {
                            1741198370269048870 => {}
                            _ => {
                                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_SIMH)
                                {
                                    m = file_is_simh(ms, &raw mut b);
                                    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                        fprintf(
                                            stderr,
                                            b"[try simh %d]\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            m,
                                        );
                                    }
                                    if php_zend_type_core::value_is_nonzero(m) {
                                        if checkdone(ms, &raw mut rv) != 0 {
                                            current_block = 1741198370269048870;
                                        } else {
                                            current_block = 11743904203796629665;
                                        }
                                    } else {
                                        current_block = 11743904203796629665;
                                    }
                                } else {
                                    current_block = 11743904203796629665;
                                }
                                match current_block {
                                    1741198370269048870 => {}
                                    _ => {
                                        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_CDF)
                                        {
                                            m = file_trycdf(ms, &raw mut b);
                                            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                                fprintf(
                                                    stderr,
                                                    b"[try cdf %d]\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    m,
                                                );
                                            }
                                            if php_zend_type_core::value_is_nonzero(m) {
                                                if checkdone(ms, &raw mut rv) != 0 {
                                                    current_block = 1741198370269048870;
                                                } else {
                                                    current_block = 11626999923138678822;
                                                }
                                            } else {
                                                current_block = 11626999923138678822;
                                            }
                                        } else {
                                            current_block = 11626999923138678822;
                                        }
                                        match current_block {
                                            1741198370269048870 => {}
                                            _ => {
                                                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_SOFT)
                                                {
                                                    m = file_softmagic(
                                                        ms,
                                                        &raw mut b,
                                                        ::core::ptr::null_mut::<uint16_t>(),
                                                        ::core::ptr::null_mut::<uint16_t>(),
                                                        BINTEST,
                                                        looks_text,
                                                    );
                                                    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                                        fprintf(
                                                            stderr,
                                                            b"[try softmagic %d]\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            m,
                                                        );
                                                    }
                                                    if m == 1 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(rbuf.is_null()) {
                                                        if file_printf(
                                                            ms,
                                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                            rbuf,
                                                        ) == -(1 as ::core::ffi::c_int)
                                                        {
                                                            current_block = 1741198370269048870;
                                                        } else {
                                                            current_block = 5141539773904409130;
                                                        }
                                                    } else {
                                                        current_block = 5141539773904409130;
                                                    }
                                                    match current_block {
                                                        1741198370269048870 => {}
                                                        _ => {
                                                            if php_zend_type_core::value_is_nonzero(m) {
                                                                if checkdone(ms, &raw mut rv) != 0 {
                                                                    current_block = 1741198370269048870;
                                                                } else {
                                                                    current_block = 7018308795614528254;
                                                                }
                                                            } else {
                                                                current_block = 7018308795614528254;
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    current_block = 7018308795614528254;
                                                }
                                                match current_block {
                                                    1741198370269048870 => {}
                                                    _ => {
                                                        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_TEXT)
                                                        {
                                                            m = file_ascmagic(ms, &raw mut b, looks_text);
                                                            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                                                                fprintf(
                                                                    stderr,
                                                                    b"[try ascmagic %d]\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    m,
                                                                );
                                                            }
                                                            if php_zend_type_core::value_is_nonzero(m) {
                                                                current_block = 1741198370269048870;
                                                            } else {
                                                                current_block = 9318044637163074614;
                                                            }
                                                        } else {
                                                            current_block = 9318044637163074614;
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
    match current_block {
        9318044637163074614 => {
            if m == 0 as ::core::ffi::c_int {
                m = 1 as ::core::ffi::c_int;
                rv = file_default(ms, nb);
                if rv == 0 as ::core::ffi::c_int {
                    if file_printf(
                        ms,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        def,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        rv = -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        _ => {}
    }
    trim_separator(ms);
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_ENCODING) {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
            if file_printf(
                ms,
                b"; charset=\0" as *const u8 as *const ::core::ffi::c_char,
            ) == -(1 as ::core::ffi::c_int)
            {
                rv = -(1 as ::core::ffi::c_int);
            }
        }
        if file_printf(ms, b"%s\0" as *const u8 as *const ::core::ffi::c_char, code_mime)
            == -(1 as ::core::ffi::c_int)
        {
            rv = -(1 as ::core::ffi::c_int);
        }
    }
    _efree(rbuf as *mut ::core::ffi::c_void);
    buffer_fini(&raw mut b);
    if php_zend_type_core::value_is_nonzero(rv) {
        return rv;
    }
    return m;
}
#[no_mangle]
pub unsafe extern "C" fn file_reset(
    mut ms: *mut magic_set,
    mut checkloaded: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(checkloaded) && (*ms).mlist[0 as ::core::ffi::c_int as usize].is_null() {
        file_error(
            ms,
            0 as ::core::ffi::c_int,
            b"no magic files loaded\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    file_clearbuf(ms);
    if php_zend_type_core::ptr_is_present((*ms).o.pbuf.is_null()) {
        _efree((*ms).o.pbuf as *mut ::core::ffi::c_void);
        (*ms).o.pbuf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*ms).event_flags &= !EVENT_HAD_ERR;
    (*ms).error = -(1 as ::core::ffi::c_int);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_getbuffer(
    mut ms: *mut magic_set,
) -> *const ::core::ffi::c_char {
    let mut pbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut op: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut np: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut psize: size_t = 0;
    let mut len: size_t = 0;
    if php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_RAW) {
        return (*ms).o.buf;
    }
    if php_zend_type_core::ptr_is_absent((*ms).o.buf.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    len = strlen((*ms).o.buf);
    if len > (SIZE_MAX as size_t).wrapping_sub(1 as size_t).wrapping_div(4 as size_t) {
        file_oomem(ms, len);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    psize = len.wrapping_mul(4 as size_t).wrapping_add(1 as size_t);
    pbuf = _erealloc((*ms).o.pbuf as *mut ::core::ffi::c_void, psize)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(pbuf.is_null()) {
        file_oomem(ms, psize);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*ms).o.pbuf = pbuf;
    np = (*ms).o.pbuf;
    op = (*ms).o.buf;
    while *op != 0 {
        if *(*__ctype_b_loc())
            .offset(*op as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            let fresh1 = op;
            op = op.offset(1);
            let fresh2 = np;
            np = np.offset(1);
            *fresh2 = *fresh1;
        } else {
            let fresh3 = np;
            np = np.offset(1);
            *fresh3 = '\\' as i32 as ::core::ffi::c_char;
            let fresh4 = np;
            np = np.offset(1);
            *fresh4 = (*op as uint32_t >> 6 as ::core::ffi::c_int & 3 as uint32_t)
                .wrapping_add('0' as i32 as uint32_t) as ::core::ffi::c_char;
            let fresh5 = np;
            np = np.offset(1);
            *fresh5 = (*op as uint32_t >> 3 as ::core::ffi::c_int & 7 as uint32_t)
                .wrapping_add('0' as i32 as uint32_t) as ::core::ffi::c_char;
            let fresh6 = np;
            np = np.offset(1);
            *fresh6 = (*op as uint32_t >> 0 as ::core::ffi::c_int & 7 as uint32_t)
                .wrapping_add('0' as i32 as uint32_t) as ::core::ffi::c_char;
            op = op.offset(1);
        }
    }
    *np = '\0' as i32 as ::core::ffi::c_char;
    return (*ms).o.pbuf;
}
#[no_mangle]
pub unsafe extern "C" fn file_check_mem(
    mut ms: *mut magic_set,
    mut level: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    if level as size_t >= (*ms).c.len {
        (*ms).c.len = (20 as ::core::ffi::c_uint).wrapping_add(level) as size_t;
        len = (*ms).c.len.wrapping_mul(::core::mem::size_of::<level_info>() as size_t);
        (*ms).c.li = (if php_zend_type_core::ptr_is_absent((*ms).c.li.is_null()) {
            if 0 != 0 {
                if len <= 8 as size_t {
                    _emalloc_8()
                } else if len <= 16 as size_t {
                    _emalloc_16()
                } else if len <= 24 as size_t {
                    _emalloc_24()
                } else if len <= 32 as size_t {
                    _emalloc_32()
                } else if len <= 40 as size_t {
                    _emalloc_40()
                } else if len <= 48 as size_t {
                    _emalloc_48()
                } else if len <= 56 as size_t {
                    _emalloc_56()
                } else if len <= 64 as size_t {
                    _emalloc_64()
                } else if len <= 80 as size_t {
                    _emalloc_80()
                } else if len <= 96 as size_t {
                    _emalloc_96()
                } else if len <= 112 as size_t {
                    _emalloc_112()
                } else if len <= 128 as size_t {
                    _emalloc_128()
                } else if len <= 160 as size_t {
                    _emalloc_160()
                } else if len <= 192 as size_t {
                    _emalloc_192()
                } else if len <= 224 as size_t {
                    _emalloc_224()
                } else if len <= 256 as size_t {
                    _emalloc_256()
                } else if len <= 320 as size_t {
                    _emalloc_320()
                } else if len <= 384 as size_t {
                    _emalloc_384()
                } else if len <= 448 as size_t {
                    _emalloc_448()
                } else if len <= 512 as size_t {
                    _emalloc_512()
                } else if len <= 640 as size_t {
                    _emalloc_640()
                } else if len <= 768 as size_t {
                    _emalloc_768()
                } else if len <= 896 as size_t {
                    _emalloc_896()
                } else if len <= 1024 as size_t {
                    _emalloc_1024()
                } else if len <= 1280 as size_t {
                    _emalloc_1280()
                } else if len <= 1536 as size_t {
                    _emalloc_1536()
                } else if len <= 1792 as size_t {
                    _emalloc_1792()
                } else if len <= 2048 as size_t {
                    _emalloc_2048()
                } else if len <= 2560 as size_t {
                    _emalloc_2560()
                } else if len <= 3072 as size_t {
                    _emalloc_3072()
                } else if len
                    <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(
                            (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                * 1 as ::core::ffi::c_int) as size_t,
                        )
                {
                    _emalloc_large(len)
                } else {
                    _emalloc_huge(len)
                }
            } else {
                _emalloc(len)
            }
        } else {
            _erealloc((*ms).c.li as *mut ::core::ffi::c_void, len)
        }) as *mut level_info;
        if php_zend_type_core::ptr_is_absent((*ms).c.li.is_null()) {
            file_oomem(ms, len);
            return -(1 as ::core::ffi::c_int);
        }
    }
    (*(*ms).c.li.offset(level as isize)).got_match = 0 as ::core::ffi::c_int;
    (*(*ms).c.li.offset(level as isize)).last_match = 0 as ::core::ffi::c_int;
    (*(*ms).c.li.offset(level as isize)).last_cond = COND_NONE;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_printedlen(mut ms: *const magic_set) -> size_t {
    return (*ms).o.blen;
}
#[no_mangle]
pub unsafe extern "C" fn file_replace(
    mut ms: *mut magic_set,
    mut pat: *const ::core::ffi::c_char,
    mut rep: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut opts: uint32_t = 0 as uint32_t;
    let mut pce: *mut pcre_cache_entry = ::core::ptr::null_mut::<pcre_cache_entry>();
    let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut repl: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut rep_cnt: size_t = 0 as size_t;
    opts = (opts as ::core::ffi::c_uint | PCRE2_MULTILINE) as uint32_t;
    pattern = convert_libmagic_pattern(pat, strlen(pat), opts);
    pce = pcre_get_compiled_regex_cache_ex(pattern, 0 as ::core::ffi::c_int != 0);
    zend_string_release_ex(pattern as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_absent(pce.is_null()) {
        rep_cnt = -(1 as ::core::ffi::c_int) as size_t;
    } else {
        repl = zend_string_init(rep, strlen(rep), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        res = php_pcre_replace_impl(
            pce,
            ::core::ptr::null_mut::<zend_string>(),
            (*ms).o.buf,
            strlen((*ms).o.buf),
            repl,
            -(1 as ::core::ffi::c_int) as size_t,
            &raw mut rep_cnt,
        );
        zend_string_release_ex(repl as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            rep_cnt = -(1 as ::core::ffi::c_int) as size_t;
        } else {
            memcpy(
                (*ms).o.buf as *mut ::core::ffi::c_void,
                &raw mut (*res).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*res).len,
            );
            *(*ms).o.buf.offset((*res).len as isize) = '\0' as i32
                as ::core::ffi::c_char;
            zend_string_release_ex(
                res as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
    }
    return rep_cnt as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_push_buffer(
    mut ms: *mut magic_set,
) -> *mut file_pushbuf_t {
    let mut pb: *mut file_pushbuf_t = ::core::ptr::null_mut::<file_pushbuf_t>();
    if php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
        return ::core::ptr::null_mut::<file_pushbuf_t>();
    }
    pb = (if 0 != 0 {
        if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<file_pushbuf_t>() as usize
            <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(
                    (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        * 1 as ::core::ffi::c_int) as size_t,
                )
        {
            _emalloc_large(::core::mem::size_of::<file_pushbuf_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<file_pushbuf_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<file_pushbuf_t>() as size_t)
    }) as *mut file_pushbuf_t;
    if php_zend_type_core::ptr_is_absent(pb.is_null()) {
        return ::core::ptr::null_mut::<file_pushbuf_t>();
    }
    (*pb).buf = (*ms).o.buf;
    (*pb).blen = (*ms).o.blen;
    (*pb).offset = (*ms).offset;
    (*ms).o.buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*ms).o.blen = 0 as size_t;
    (*ms).offset = 0 as uint32_t;
    return pb;
}
#[no_mangle]
pub unsafe extern "C" fn file_pop_buffer(
    mut ms: *mut magic_set,
    mut pb: *mut file_pushbuf_t,
) -> *mut ::core::ffi::c_char {
    let mut rbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::flags_any_set((*ms).event_flags, EVENT_HAD_ERR) {
        _efree((*pb).buf as *mut ::core::ffi::c_void);
        _efree(pb as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    rbuf = (*ms).o.buf;
    (*ms).o.buf = (*pb).buf;
    (*ms).o.blen = (*pb).blen;
    (*ms).offset = (*pb).offset;
    _efree(pb as *mut ::core::ffi::c_void);
    return rbuf;
}
#[no_mangle]
pub unsafe extern "C" fn file_printable(
    mut ms: *mut magic_set,
    mut buf: *mut ::core::ffi::c_char,
    mut bufsiz: size_t,
    mut str: *const ::core::ffi::c_char,
    mut slen: size_t,
) -> *mut ::core::ffi::c_char {
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut eptr: *mut ::core::ffi::c_char = buf
        .offset(bufsiz as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut s: *const ::core::ffi::c_uchar = str as uintptr_t
        as *const ::core::ffi::c_uchar;
    let mut es: *const ::core::ffi::c_uchar = s.offset(slen as isize);
    ptr = buf;
    while ptr < eptr && s < es && php_zend_type_core::value_is_nonzero(*s as ::core::ffi::c_int) {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_RAW)
            || *(*__ctype_b_loc()).offset(*s as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            let fresh7 = ptr;
            ptr = ptr.offset(1);
            *fresh7 = *s as ::core::ffi::c_char;
        } else {
            if ptr >= eptr.offset(-(3 as ::core::ffi::c_int as isize)) {
                break;
            }
            let fresh8 = ptr;
            ptr = ptr.offset(1);
            *fresh8 = '\\' as i32 as ::core::ffi::c_char;
            let fresh9 = ptr;
            ptr = ptr.offset(1);
            *fresh9 = (*s as ::core::ffi::c_uint >> 6 as ::core::ffi::c_int
                & 7 as ::core::ffi::c_uint)
                .wrapping_add('0' as i32 as ::core::ffi::c_uint) as ::core::ffi::c_char;
            let fresh10 = ptr;
            ptr = ptr.offset(1);
            *fresh10 = (*s as ::core::ffi::c_uint >> 3 as ::core::ffi::c_int
                & 7 as ::core::ffi::c_uint)
                .wrapping_add('0' as i32 as ::core::ffi::c_uint) as ::core::ffi::c_char;
            let fresh11 = ptr;
            ptr = ptr.offset(1);
            *fresh11 = (*s as ::core::ffi::c_uint >> 0 as ::core::ffi::c_int
                & 7 as ::core::ffi::c_uint)
                .wrapping_add('0' as i32 as ::core::ffi::c_uint) as ::core::ffi::c_char;
        }
        s = s.offset(1);
    }
    *ptr = '\0' as i32 as ::core::ffi::c_char;
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn file_parse_guid(
    mut s: *const ::core::ffi::c_char,
    mut guid: *mut uint64_t,
) -> ::core::ffi::c_int {
    let mut g: *mut guid = guid as *mut ::core::ffi::c_void as *mut guid;
    return if sscanf(
        s,
        b"%8x-%4hx-%4hx-%2hhx%2hhx-%2hhx%2hhx%2hhx%2hhx%2hhx%2hhx\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*g).data1,
        &raw mut (*g).data2,
        &raw mut (*g).data3,
        (&raw mut (*g).data4 as *mut uint8_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(4 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(5 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(6 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
        (&raw mut (*g).data4 as *mut uint8_t).offset(7 as ::core::ffi::c_int as isize)
            as *mut uint8_t,
    ) == 11 as ::core::ffi::c_int
    {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn file_print_guid(
    mut str: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut guid: *const uint64_t,
) -> ::core::ffi::c_int {
    let mut g: *const guid = guid as *const ::core::ffi::c_void as *const guid;
    return ap_php_snprintf(
        str,
        len,
        b"%.8X-%.4hX-%.4hX-%.2hhX%.2hhX-%.2hhX%.2hhX%.2hhX%.2hhX%.2hhX%.2hhX\0"
            as *const u8 as *const ::core::ffi::c_char,
        (*g).data1,
        (*g).data2 as ::core::ffi::c_int,
        (*g).data3 as ::core::ffi::c_int,
        (*g).data4[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*g).data4[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn file_clear_closexec(
    mut fd: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return fcntl(fd, F_SETFD, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn file_strtrim(
    mut str: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    while *(*__ctype_b_loc())
        .offset(*str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        str = str.offset(1);
    }
    last = str;
    while *last != 0 {
        last = last.offset(1);
    }
    last = last.offset(-1);
    while *(*__ctype_b_loc())
        .offset(*last as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        last = last.offset(-1);
    }
    last = last.offset(1);
    *last = '\0' as i32 as ::core::ffi::c_char;
    return str;
}
pub const MAGIC_DEBUG: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_CONTINUE: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAGIC_RAW: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_TAR: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_SOFT: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_TEXT: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_CDF: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_CSV: ::core::ffi::c_int = 0x80000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_ENCODING: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_JSON: ::core::ffi::c_int = 0x400000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_SIMH: ::core::ffi::c_int = 0x800000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
