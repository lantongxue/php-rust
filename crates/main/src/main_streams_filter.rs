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
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn zend_list_delete(res: *mut zend_resource) -> zend_result;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    static mut file_globals: php_file_globals;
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
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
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
pub struct _php_stream_filter_factory {
    pub create_filter: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zval,
            uint8_t,
        ) -> *mut php_stream_filter,
    >,
}
pub type php_stream_filter_factory = _php_stream_filter_factory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
static mut stream_filters_hash: HashTable = _zend_array {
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
};
#[no_mangle]
pub unsafe extern "C" fn php_get_stream_filters_hash_global() -> *mut HashTable {
    return &raw mut stream_filters_hash;
}
#[no_mangle]
pub unsafe extern "C" fn _php_get_stream_filters_hash() -> *mut HashTable {
    return if php_zend_type_core::ptr_is_present(file_globals.stream_filters.is_null()) {
        file_globals.stream_filters
    } else {
        &raw mut stream_filters_hash
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_register_factory(
    mut filterpattern: *const ::core::ffi::c_char,
    mut factory: *const php_stream_filter_factory,
) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut str: *mut zend_string = zend_string_init_interned.expect("non-null function pointer")(
        filterpattern,
        strlen(filterpattern),
        true_0 != 0,
    ) as *mut zend_string;
    ret = (if !zend_hash_add_ptr(
        &raw mut stream_filters_hash,
        str as *mut zend_string,
        factory as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
    zend_string_release_ex(str as *mut zend_string, true_0 != 0);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_unregister_factory(
    mut filterpattern: *const ::core::ffi::c_char,
) -> zend_result {
    return zend_hash_str_del(
        &raw mut stream_filters_hash,
        filterpattern,
        strlen(filterpattern),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_register_factory_volatile(
    mut filterpattern: *mut zend_string,
    mut factory: *const php_stream_filter_factory,
) -> zend_result {
    if php_zend_type_core::ptr_is_absent(file_globals.stream_filters.is_null()) {
        file_globals.stream_filters = (if 0 != 0 {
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
            file_globals.stream_filters,
            zend_hash_num_elements(&raw mut stream_filters_hash).wrapping_add(1 as uint32_t),
            None,
            0 as ::core::ffi::c_int != 0,
        );
        zend_hash_copy(
            file_globals.stream_filters,
            &raw mut stream_filters_hash,
            None,
        );
    }
    return (if !zend_hash_add_ptr(
        file_globals.stream_filters,
        filterpattern as *mut zend_string,
        factory as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_new(
    mut stream: *const php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
    mut own_buf: uint8_t,
    mut buf_persistent: uint8_t,
) -> *mut php_stream_bucket {
    let mut is_persistent: bool = (*stream).is_persistent() != 0;
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    bucket = (if php_zend_type_core::value_is_nonzero(is_persistent as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<php_stream_bucket>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_stream_bucket>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<php_stream_bucket>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream_bucket>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream_bucket>() as size_t)
    }) as *mut php_stream_bucket;
    (*bucket).prev = ::core::ptr::null_mut::<php_stream_bucket>();
    (*bucket).next = (*bucket).prev;
    if php_zend_type_core::value_is_nonzero(is_persistent as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(buf_persistent) {
        (*bucket).buf = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(buflen)
        } else if 0 != 0 {
            if buflen <= 8 as size_t {
                _emalloc_8()
            } else if buflen <= 16 as size_t {
                _emalloc_16()
            } else if buflen <= 24 as size_t {
                _emalloc_24()
            } else if buflen <= 32 as size_t {
                _emalloc_32()
            } else if buflen <= 40 as size_t {
                _emalloc_40()
            } else if buflen <= 48 as size_t {
                _emalloc_48()
            } else if buflen <= 56 as size_t {
                _emalloc_56()
            } else if buflen <= 64 as size_t {
                _emalloc_64()
            } else if buflen <= 80 as size_t {
                _emalloc_80()
            } else if buflen <= 96 as size_t {
                _emalloc_96()
            } else if buflen <= 112 as size_t {
                _emalloc_112()
            } else if buflen <= 128 as size_t {
                _emalloc_128()
            } else if buflen <= 160 as size_t {
                _emalloc_160()
            } else if buflen <= 192 as size_t {
                _emalloc_192()
            } else if buflen <= 224 as size_t {
                _emalloc_224()
            } else if buflen <= 256 as size_t {
                _emalloc_256()
            } else if buflen <= 320 as size_t {
                _emalloc_320()
            } else if buflen <= 384 as size_t {
                _emalloc_384()
            } else if buflen <= 448 as size_t {
                _emalloc_448()
            } else if buflen <= 512 as size_t {
                _emalloc_512()
            } else if buflen <= 640 as size_t {
                _emalloc_640()
            } else if buflen <= 768 as size_t {
                _emalloc_768()
            } else if buflen <= 896 as size_t {
                _emalloc_896()
            } else if buflen <= 1024 as size_t {
                _emalloc_1024()
            } else if buflen <= 1280 as size_t {
                _emalloc_1280()
            } else if buflen <= 1536 as size_t {
                _emalloc_1536()
            } else if buflen <= 1792 as size_t {
                _emalloc_1792()
            } else if buflen <= 2048 as size_t {
                _emalloc_2048()
            } else if buflen <= 2560 as size_t {
                _emalloc_2560()
            } else if buflen <= 3072 as size_t {
                _emalloc_3072()
            } else if buflen <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(buflen)
            } else {
                _emalloc_huge(buflen)
            }
        } else {
            _emalloc(buflen)
        }) as *mut ::core::ffi::c_char;
        memcpy(
            (*bucket).buf as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            buflen,
        );
        (*bucket).buflen = buflen;
        (*bucket).own_buf = true_0 != 0;
    } else {
        (*bucket).buf = buf;
        (*bucket).buflen = buflen;
        (*bucket).own_buf = php_zend_type_core::value_is_nonzero(own_buf);
    }
    (*bucket).is_persistent = is_persistent;
    (*bucket).refcount = 1 as ::core::ffi::c_int;
    (*bucket).brigade = ::core::ptr::null_mut::<php_stream_bucket_brigade>();
    return bucket;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_make_writeable(
    mut bucket: *mut php_stream_bucket,
) -> *mut php_stream_bucket {
    let mut retval: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    php_stream_bucket_unlink(bucket);
    if (*bucket).refcount == 1 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero((*bucket).own_buf as ::core::ffi::c_int)
    {
        return bucket;
    }
    retval = (if php_zend_type_core::value_is_nonzero((*bucket).is_persistent as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<php_stream_bucket>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_stream_bucket>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream_bucket>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<php_stream_bucket>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream_bucket>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream_bucket>() as size_t)
    }) as *mut php_stream_bucket;
    memcpy(
        retval as *mut ::core::ffi::c_void,
        bucket as *const ::core::ffi::c_void,
        ::core::mem::size_of::<php_stream_bucket>() as size_t,
    );
    (*retval).buf = (if php_zend_type_core::value_is_nonzero((*retval).is_persistent as ::core::ffi::c_int) {
        __zend_malloc((*retval).buflen)
    } else if 0 != 0 {
        if (*retval).buflen <= 8 as size_t {
            _emalloc_8()
        } else if (*retval).buflen <= 16 as size_t {
            _emalloc_16()
        } else if (*retval).buflen <= 24 as size_t {
            _emalloc_24()
        } else if (*retval).buflen <= 32 as size_t {
            _emalloc_32()
        } else if (*retval).buflen <= 40 as size_t {
            _emalloc_40()
        } else if (*retval).buflen <= 48 as size_t {
            _emalloc_48()
        } else if (*retval).buflen <= 56 as size_t {
            _emalloc_56()
        } else if (*retval).buflen <= 64 as size_t {
            _emalloc_64()
        } else if (*retval).buflen <= 80 as size_t {
            _emalloc_80()
        } else if (*retval).buflen <= 96 as size_t {
            _emalloc_96()
        } else if (*retval).buflen <= 112 as size_t {
            _emalloc_112()
        } else if (*retval).buflen <= 128 as size_t {
            _emalloc_128()
        } else if (*retval).buflen <= 160 as size_t {
            _emalloc_160()
        } else if (*retval).buflen <= 192 as size_t {
            _emalloc_192()
        } else if (*retval).buflen <= 224 as size_t {
            _emalloc_224()
        } else if (*retval).buflen <= 256 as size_t {
            _emalloc_256()
        } else if (*retval).buflen <= 320 as size_t {
            _emalloc_320()
        } else if (*retval).buflen <= 384 as size_t {
            _emalloc_384()
        } else if (*retval).buflen <= 448 as size_t {
            _emalloc_448()
        } else if (*retval).buflen <= 512 as size_t {
            _emalloc_512()
        } else if (*retval).buflen <= 640 as size_t {
            _emalloc_640()
        } else if (*retval).buflen <= 768 as size_t {
            _emalloc_768()
        } else if (*retval).buflen <= 896 as size_t {
            _emalloc_896()
        } else if (*retval).buflen <= 1024 as size_t {
            _emalloc_1024()
        } else if (*retval).buflen <= 1280 as size_t {
            _emalloc_1280()
        } else if (*retval).buflen <= 1536 as size_t {
            _emalloc_1536()
        } else if (*retval).buflen <= 1792 as size_t {
            _emalloc_1792()
        } else if (*retval).buflen <= 2048 as size_t {
            _emalloc_2048()
        } else if (*retval).buflen <= 2560 as size_t {
            _emalloc_2560()
        } else if (*retval).buflen <= 3072 as size_t {
            _emalloc_3072()
        } else if (*retval).buflen <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*retval).buflen)
        } else {
            _emalloc_huge((*retval).buflen)
        }
    } else {
        _emalloc((*retval).buflen)
    }) as *mut ::core::ffi::c_char;
    memcpy(
        (*retval).buf as *mut ::core::ffi::c_void,
        (*bucket).buf as *const ::core::ffi::c_void,
        (*retval).buflen,
    );
    (*retval).refcount = 1 as ::core::ffi::c_int;
    (*retval).own_buf = true_0 != 0;
    php_stream_bucket_delref(bucket);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_split(
    mut in_0: *mut php_stream_bucket,
    mut left: *mut *mut php_stream_bucket,
    mut right: *mut *mut php_stream_bucket,
    mut length: size_t,
) -> ::core::ffi::c_int {
    *left = (if php_zend_type_core::value_is_nonzero((*in_0).is_persistent as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_stream_bucket>() as size_t,
        )
    } else {
        _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<php_stream_bucket>() as size_t,
        )
    }) as *mut php_stream_bucket;
    *right = (if php_zend_type_core::value_is_nonzero((*in_0).is_persistent as ::core::ffi::c_int) {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<php_stream_bucket>() as size_t,
        )
    } else {
        _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<php_stream_bucket>() as size_t,
        )
    }) as *mut php_stream_bucket;
    (**left).buf = (if php_zend_type_core::value_is_nonzero((*in_0).is_persistent as ::core::ffi::c_int) {
        __zend_malloc(length)
    } else if 0 != 0 {
        if length <= 8 as size_t {
            _emalloc_8()
        } else if length <= 16 as size_t {
            _emalloc_16()
        } else if length <= 24 as size_t {
            _emalloc_24()
        } else if length <= 32 as size_t {
            _emalloc_32()
        } else if length <= 40 as size_t {
            _emalloc_40()
        } else if length <= 48 as size_t {
            _emalloc_48()
        } else if length <= 56 as size_t {
            _emalloc_56()
        } else if length <= 64 as size_t {
            _emalloc_64()
        } else if length <= 80 as size_t {
            _emalloc_80()
        } else if length <= 96 as size_t {
            _emalloc_96()
        } else if length <= 112 as size_t {
            _emalloc_112()
        } else if length <= 128 as size_t {
            _emalloc_128()
        } else if length <= 160 as size_t {
            _emalloc_160()
        } else if length <= 192 as size_t {
            _emalloc_192()
        } else if length <= 224 as size_t {
            _emalloc_224()
        } else if length <= 256 as size_t {
            _emalloc_256()
        } else if length <= 320 as size_t {
            _emalloc_320()
        } else if length <= 384 as size_t {
            _emalloc_384()
        } else if length <= 448 as size_t {
            _emalloc_448()
        } else if length <= 512 as size_t {
            _emalloc_512()
        } else if length <= 640 as size_t {
            _emalloc_640()
        } else if length <= 768 as size_t {
            _emalloc_768()
        } else if length <= 896 as size_t {
            _emalloc_896()
        } else if length <= 1024 as size_t {
            _emalloc_1024()
        } else if length <= 1280 as size_t {
            _emalloc_1280()
        } else if length <= 1536 as size_t {
            _emalloc_1536()
        } else if length <= 1792 as size_t {
            _emalloc_1792()
        } else if length <= 2048 as size_t {
            _emalloc_2048()
        } else if length <= 2560 as size_t {
            _emalloc_2560()
        } else if length <= 3072 as size_t {
            _emalloc_3072()
        } else if length <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(length)
        } else {
            _emalloc_huge(length)
        }
    } else {
        _emalloc(length)
    }) as *mut ::core::ffi::c_char;
    (**left).buflen = length;
    memcpy(
        (**left).buf as *mut ::core::ffi::c_void,
        (*in_0).buf as *const ::core::ffi::c_void,
        length,
    );
    (**left).refcount = 1 as ::core::ffi::c_int;
    (**left).own_buf = true_0 != 0;
    (**left).is_persistent = (*in_0).is_persistent;
    (**right).buflen = (*in_0).buflen.wrapping_sub(length);
    (**right).buf = (if php_zend_type_core::value_is_nonzero((*in_0).is_persistent as ::core::ffi::c_int) {
        __zend_malloc((**right).buflen)
    } else if 0 != 0 {
        if (**right).buflen <= 8 as size_t {
            _emalloc_8()
        } else if (**right).buflen <= 16 as size_t {
            _emalloc_16()
        } else if (**right).buflen <= 24 as size_t {
            _emalloc_24()
        } else if (**right).buflen <= 32 as size_t {
            _emalloc_32()
        } else if (**right).buflen <= 40 as size_t {
            _emalloc_40()
        } else if (**right).buflen <= 48 as size_t {
            _emalloc_48()
        } else if (**right).buflen <= 56 as size_t {
            _emalloc_56()
        } else if (**right).buflen <= 64 as size_t {
            _emalloc_64()
        } else if (**right).buflen <= 80 as size_t {
            _emalloc_80()
        } else if (**right).buflen <= 96 as size_t {
            _emalloc_96()
        } else if (**right).buflen <= 112 as size_t {
            _emalloc_112()
        } else if (**right).buflen <= 128 as size_t {
            _emalloc_128()
        } else if (**right).buflen <= 160 as size_t {
            _emalloc_160()
        } else if (**right).buflen <= 192 as size_t {
            _emalloc_192()
        } else if (**right).buflen <= 224 as size_t {
            _emalloc_224()
        } else if (**right).buflen <= 256 as size_t {
            _emalloc_256()
        } else if (**right).buflen <= 320 as size_t {
            _emalloc_320()
        } else if (**right).buflen <= 384 as size_t {
            _emalloc_384()
        } else if (**right).buflen <= 448 as size_t {
            _emalloc_448()
        } else if (**right).buflen <= 512 as size_t {
            _emalloc_512()
        } else if (**right).buflen <= 640 as size_t {
            _emalloc_640()
        } else if (**right).buflen <= 768 as size_t {
            _emalloc_768()
        } else if (**right).buflen <= 896 as size_t {
            _emalloc_896()
        } else if (**right).buflen <= 1024 as size_t {
            _emalloc_1024()
        } else if (**right).buflen <= 1280 as size_t {
            _emalloc_1280()
        } else if (**right).buflen <= 1536 as size_t {
            _emalloc_1536()
        } else if (**right).buflen <= 1792 as size_t {
            _emalloc_1792()
        } else if (**right).buflen <= 2048 as size_t {
            _emalloc_2048()
        } else if (**right).buflen <= 2560 as size_t {
            _emalloc_2560()
        } else if (**right).buflen <= 3072 as size_t {
            _emalloc_3072()
        } else if (**right).buflen <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((**right).buflen)
        } else {
            _emalloc_huge((**right).buflen)
        }
    } else {
        _emalloc((**right).buflen)
    }) as *mut ::core::ffi::c_char;
    memcpy(
        (**right).buf as *mut ::core::ffi::c_void,
        (*in_0).buf.offset(length as isize) as *const ::core::ffi::c_void,
        (**right).buflen,
    );
    (**right).refcount = 1 as ::core::ffi::c_int;
    (**right).own_buf = true_0 != 0;
    (**right).is_persistent = (*in_0).is_persistent;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_delref(mut bucket: *mut php_stream_bucket) {
    (*bucket).refcount -= 1;
    if (*bucket).refcount == 0 as ::core::ffi::c_int {
        if (*bucket).own_buf {
            if php_zend_type_core::value_is_nonzero((*bucket).is_persistent as ::core::ffi::c_int) {
                free((*bucket).buf as *mut ::core::ffi::c_void);
            } else {
                _efree((*bucket).buf as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::value_is_nonzero((*bucket).is_persistent as ::core::ffi::c_int) {
            free(bucket as *mut ::core::ffi::c_void);
        } else {
            _efree(bucket as *mut ::core::ffi::c_void);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_prepend(
    mut brigade: *mut php_stream_bucket_brigade,
    mut bucket: *mut php_stream_bucket,
) {
    (*bucket).next = (*brigade).head;
    (*bucket).prev = ::core::ptr::null_mut::<php_stream_bucket>();
    if php_zend_type_core::ptr_is_present((*brigade).head.is_null()) {
        (*(*brigade).head).prev = bucket;
    } else {
        (*brigade).tail = bucket;
    }
    (*brigade).head = bucket;
    (*bucket).brigade = brigade;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_append(
    mut brigade: *mut php_stream_bucket_brigade,
    mut bucket: *mut php_stream_bucket,
) {
    if (*brigade).tail == bucket {
        return;
    }
    (*bucket).prev = (*brigade).tail;
    (*bucket).next = ::core::ptr::null_mut::<php_stream_bucket>();
    if php_zend_type_core::ptr_is_present((*brigade).tail.is_null()) {
        (*(*brigade).tail).next = bucket;
    } else {
        (*brigade).head = bucket;
    }
    (*brigade).tail = bucket;
    (*bucket).brigade = brigade;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_bucket_unlink(mut bucket: *mut php_stream_bucket) {
    if php_zend_type_core::ptr_is_present((*bucket).prev.is_null()) {
        (*(*bucket).prev).next = (*bucket).next;
    } else if php_zend_type_core::ptr_is_present((*bucket).brigade.is_null()) {
        (*(*bucket).brigade).head = (*bucket).next;
    }
    if php_zend_type_core::ptr_is_present((*bucket).next.is_null()) {
        (*(*bucket).next).prev = (*bucket).prev;
    } else if php_zend_type_core::ptr_is_present((*bucket).brigade.is_null()) {
        (*(*bucket).brigade).tail = (*bucket).prev;
    }
    (*bucket).brigade = ::core::ptr::null_mut::<php_stream_bucket_brigade>();
    (*bucket).prev = ::core::ptr::null_mut::<php_stream_bucket>();
    (*bucket).next = (*bucket).prev;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_create(
    mut filtername: *const ::core::ffi::c_char,
    mut filterparams: *mut zval,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut filter_hash: *mut HashTable = if php_zend_type_core::ptr_is_present(file_globals.stream_filters.is_null()) {
        file_globals.stream_filters
    } else {
        &raw mut stream_filters_hash
    };
    let mut factory: *const php_stream_filter_factory =
        ::core::ptr::null::<php_stream_filter_factory>();
    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<php_stream_filter>();
    let mut n: size_t = 0;
    let mut period: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    n = strlen(filtername);
    factory =
        zend_hash_str_find_ptr(filter_hash, filtername, n) as *const php_stream_filter_factory;
    if php_zend_type_core::ptr_is_present(factory.is_null()) {
        filter = (*factory).create_filter.expect("non-null function pointer")(
            filtername,
            filterparams,
            persistent,
        );
    } else {
        period = strrchr(filtername, '.' as i32);
        if php_zend_type_core::ptr_is_present(period.is_null()) {
            let mut wildname: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            wildname = _safe_emalloc(1 as size_t, n, 3 as size_t) as *mut ::core::ffi::c_char;
            memcpy(
                wildname as *mut ::core::ffi::c_void,
                filtername as *const ::core::ffi::c_void,
                n.wrapping_add(1 as size_t),
            );
            let mut new_period: *mut ::core::ffi::c_char =
                wildname.offset(period.offset_from(filtername) as ::core::ffi::c_long as isize);
            while php_zend_type_core::ptr_is_present(new_period.is_null()) && php_zend_type_core::ptr_is_absent(filter.is_null()) {
                *new_period.offset(1 as ::core::ffi::c_int as isize) =
                    '*' as i32 as ::core::ffi::c_char;
                *new_period.offset(2 as ::core::ffi::c_int as isize) =
                    '\0' as i32 as ::core::ffi::c_char;
                factory = zend_hash_str_find_ptr(filter_hash, wildname, strlen(wildname))
                    as *const php_stream_filter_factory;
                if php_zend_type_core::ptr_is_present(factory.is_null()) {
                    filter = (*factory).create_filter.expect("non-null function pointer")(
                        filtername,
                        filterparams,
                        persistent,
                    );
                }
                *new_period = '\0' as i32 as ::core::ffi::c_char;
                new_period = strrchr(wildname, '.' as i32);
            }
            _efree(wildname as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
        if php_zend_type_core::ptr_is_absent(factory.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to locate filter \"%s\"\0" as *const u8 as *const ::core::ffi::c_char,
                filtername,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to create or locate filter \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                filtername,
            );
        }
    }
    return filter;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_filter_alloc(
    mut fops: *const php_stream_filter_ops,
    mut abstract_0: *mut ::core::ffi::c_void,
    mut persistent: uint8_t,
) -> *mut php_stream_filter {
    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<php_stream_filter>();
    filter = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(::core::mem::size_of::<php_stream_filter>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_stream_filter>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stream_filter>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<php_stream_filter>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stream_filter>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stream_filter>() as size_t)
    }) as *mut php_stream_filter;
    memset(
        filter as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stream_filter>() as size_t,
    );
    (*filter).fops = fops;
    (*filter).abstract_0.value.ptr = abstract_0;
    (*filter).is_persistent = persistent as ::core::ffi::c_int;
    return filter;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_free(mut filter: *mut php_stream_filter) {
    if (*(*filter).fops).dtor.is_some() {
        (*(*filter).fops).dtor.expect("non-null function pointer")(filter);
    }
    if php_zend_type_core::value_is_nonzero((*filter).is_persistent) {
        free(filter as *mut ::core::ffi::c_void);
    } else {
        _efree(filter as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_prepend_ex(
    mut chain: *mut php_stream_filter_chain,
    mut filter: *mut php_stream_filter,
) {
    (*filter).next = (*chain).head;
    (*filter).prev = ::core::ptr::null_mut::<php_stream_filter>();
    if php_zend_type_core::ptr_is_present((*chain).head.is_null()) {
        (*(*chain).head).prev = filter;
    } else {
        (*chain).tail = filter;
    }
    (*chain).head = filter;
    (*filter).chain = chain;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_filter_prepend(
    mut chain: *mut php_stream_filter_chain,
    mut filter: *mut php_stream_filter,
) {
    php_stream_filter_prepend_ex(chain, filter);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_append_ex(
    mut chain: *mut php_stream_filter_chain,
    mut filter: *mut php_stream_filter,
) -> zend_result {
    let mut stream: *mut php_stream = (*chain).stream;
    (*filter).prev = (*chain).tail;
    (*filter).next = ::core::ptr::null_mut::<php_stream_filter>();
    if php_zend_type_core::ptr_is_present((*chain).tail.is_null()) {
        (*(*chain).tail).next = filter;
    } else {
        (*chain).head = filter;
    }
    (*chain).tail = filter;
    (*filter).chain = chain;
    if &raw mut (*stream).readfilters == chain
        && (*stream).writepos - (*stream).readpos > 0 as zend_off_t
    {
        let mut brig_in: php_stream_bucket_brigade = _php_stream_bucket_brigade {
            head: ::core::ptr::null_mut::<php_stream_bucket>(),
            tail: ::core::ptr::null_mut::<php_stream_bucket>(),
        };
        let mut brig_out: php_stream_bucket_brigade = _php_stream_bucket_brigade {
            head: ::core::ptr::null_mut::<php_stream_bucket>(),
            tail: ::core::ptr::null_mut::<php_stream_bucket>(),
        };
        let mut brig_inp: *mut php_stream_bucket_brigade = &raw mut brig_in;
        let mut brig_outp: *mut php_stream_bucket_brigade = &raw mut brig_out;
        let mut status: php_stream_filter_status_t = PSFS_ERR_FATAL;
        let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
        let mut consumed: size_t = 0 as size_t;
        bucket = php_stream_bucket_new(
            stream,
            ((*stream).readbuf as *mut ::core::ffi::c_char).offset((*stream).readpos as isize),
            ((*stream).writepos - (*stream).readpos) as size_t,
            0 as uint8_t,
            0 as uint8_t,
        );
        php_stream_bucket_append(brig_inp, bucket);
        let mut orig_no_remove: uint32_t =
            (*stream).flags & PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
        (*stream).flags |= PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
        status = (*(*filter).fops).filter.expect("non-null function pointer")(
            stream,
            filter,
            brig_inp,
            brig_outp,
            &raw mut consumed,
            PSFS_FLAG_NORMAL,
        );
        (*stream).flags &= !PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE as uint32_t;
        (*stream).flags |= orig_no_remove;
        if ((*stream).readpos as size_t).wrapping_add(consumed)
            > (*stream).writepos as uint32_t as size_t
        {
            status = PSFS_ERR_FATAL;
        }
        match status as ::core::ffi::c_uint {
            0 => {
                while php_zend_type_core::ptr_is_present(brig_in.head.is_null()) {
                    bucket = brig_in.head;
                    php_stream_bucket_unlink(bucket);
                    php_stream_bucket_delref(bucket);
                }
                while php_zend_type_core::ptr_is_present(brig_out.head.is_null()) {
                    bucket = brig_out.head;
                    php_stream_bucket_unlink(bucket);
                    php_stream_bucket_delref(bucket);
                }
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Filter failed to process pre-buffered data\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
            1 => {
                (*stream).readpos = 0 as zend_off_t;
                (*stream).writepos = 0 as zend_off_t;
                while php_zend_type_core::ptr_is_present(brig_out.head.is_null()) {
                    bucket = brig_out.head;
                    php_stream_bucket_unlink(bucket);
                    php_stream_bucket_delref(bucket);
                }
            }
            2 => {
                (*stream).writepos = 0 as zend_off_t;
                (*stream).readpos = 0 as zend_off_t;
                while php_zend_type_core::ptr_is_present((*brig_outp).head.is_null()) {
                    bucket = (*brig_outp).head;
                    if (*stream)
                        .readbuflen
                        .wrapping_sub((*stream).writepos as size_t)
                        < (*bucket).buflen
                    {
                        (*stream).readbuflen = (*stream).readbuflen.wrapping_add((*bucket).buflen);
                        (*stream).readbuf = (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int)
                        {
                            __zend_realloc(
                                (*stream).readbuf as *mut ::core::ffi::c_void,
                                (*stream).readbuflen,
                            )
                        } else {
                            _erealloc(
                                (*stream).readbuf as *mut ::core::ffi::c_void,
                                (*stream).readbuflen,
                            )
                        }) as *mut ::core::ffi::c_uchar;
                    }
                    memcpy(
                        (*stream).readbuf.offset((*stream).writepos as isize)
                            as *mut ::core::ffi::c_void,
                        (*bucket).buf as *const ::core::ffi::c_void,
                        (*bucket).buflen,
                    );
                    (*stream).writepos = ((*stream).writepos as size_t)
                        .wrapping_add((*bucket).buflen)
                        as zend_off_t as zend_off_t;
                    php_stream_bucket_unlink(bucket);
                    php_stream_bucket_delref(bucket);
                }
            }
            _ => {}
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_filter_append(
    mut chain: *mut php_stream_filter_chain,
    mut filter: *mut php_stream_filter,
) {
    if php_stream_filter_append_ex(chain, filter) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int
    {
        if (*chain).head == filter {
            (*chain).head = ::core::ptr::null_mut::<php_stream_filter>();
            (*chain).tail = ::core::ptr::null_mut::<php_stream_filter>();
        } else {
            (*(*filter).prev).next = ::core::ptr::null_mut::<php_stream_filter>();
            (*chain).tail = (*filter).prev;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_filter_flush(
    mut filter: *mut php_stream_filter,
    mut finish: bool,
) -> zend_result {
    let mut brig_a: php_stream_bucket_brigade = _php_stream_bucket_brigade {
        head: ::core::ptr::null_mut::<php_stream_bucket>(),
        tail: ::core::ptr::null_mut::<php_stream_bucket>(),
    };
    let mut brig_b: php_stream_bucket_brigade = _php_stream_bucket_brigade {
        head: ::core::ptr::null_mut::<php_stream_bucket>(),
        tail: ::core::ptr::null_mut::<php_stream_bucket>(),
    };
    let mut inp: *mut php_stream_bucket_brigade = &raw mut brig_a;
    let mut outp: *mut php_stream_bucket_brigade = &raw mut brig_b;
    let mut brig_temp: *mut php_stream_bucket_brigade =
        ::core::ptr::null_mut::<php_stream_bucket_brigade>();
    let mut bucket: *mut php_stream_bucket = ::core::ptr::null_mut::<php_stream_bucket>();
    let mut chain: *mut php_stream_filter_chain =
        ::core::ptr::null_mut::<php_stream_filter_chain>();
    let mut current: *mut php_stream_filter = ::core::ptr::null_mut::<php_stream_filter>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut flushed_size: size_t = 0 as size_t;
    let mut flags: ::core::ffi::c_int = if php_zend_type_core::value_is_nonzero(finish as ::core::ffi::c_int) {
        PSFS_FLAG_FLUSH_CLOSE
    } else {
        PSFS_FLAG_FLUSH_INC
    };
    if php_zend_type_core::ptr_is_absent((*filter).chain.is_null()) || (*(*filter).chain).stream.is_null() {
        return FAILURE;
    }
    chain = (*filter).chain;
    stream = (*chain).stream;
    let mut no_remove_flag: uint32_t = (if chain == &raw mut (*stream).readfilters {
        PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE
    } else {
        PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE
    }) as uint32_t;
    let mut orig_no_remove: uint32_t = (*stream).flags & no_remove_flag;
    (*stream).flags |= no_remove_flag;
    current = filter;
    while php_zend_type_core::ptr_is_present(current.is_null()) {
        let mut status: php_stream_filter_status_t = PSFS_ERR_FATAL;
        status = (*(*current).fops)
            .filter
            .expect("non-null function pointer")(
            stream,
            current,
            inp,
            outp,
            ::core::ptr::null_mut::<size_t>(),
            flags,
        );
        if status as ::core::ffi::c_uint
            == PSFS_FEED_ME as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*stream).flags &= !no_remove_flag;
            (*stream).flags |= orig_no_remove;
            return SUCCESS;
        }
        if status as ::core::ffi::c_uint
            == PSFS_ERR_FATAL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*stream).flags &= !no_remove_flag;
            (*stream).flags |= orig_no_remove;
            return FAILURE;
        }
        brig_temp = inp;
        inp = outp;
        outp = brig_temp;
        (*outp).head = ::core::ptr::null_mut::<php_stream_bucket>();
        (*outp).tail = ::core::ptr::null_mut::<php_stream_bucket>();
        flags = PSFS_FLAG_NORMAL;
        current = (*current).next;
    }
    (*stream).flags &= !no_remove_flag;
    (*stream).flags |= orig_no_remove;
    bucket = (*inp).head;
    while php_zend_type_core::ptr_is_present(bucket.is_null()) {
        flushed_size = flushed_size.wrapping_add((*bucket).buflen);
        bucket = (*bucket).next;
    }
    if php_zend_type_core::value_is_zero(flushed_size) {
        return SUCCESS;
    }
    if chain == &raw mut (*stream).readfilters {
        if php_zend_type_core::value_is_positive((*stream).readpos) {
            memmove(
                (*stream).readbuf as *mut ::core::ffi::c_void,
                (*stream).readbuf.offset((*stream).readpos as isize) as *const ::core::ffi::c_void,
                ((*stream).writepos - (*stream).readpos) as size_t,
            );
            (*stream).writepos -= (*stream).readpos;
            (*stream).readpos = 0 as zend_off_t;
        }
        if flushed_size
            > (*stream)
                .readbuflen
                .wrapping_sub((*stream).writepos as size_t)
        {
            (*stream).readbuflen = ((*stream).writepos as size_t)
                .wrapping_add(flushed_size)
                .wrapping_add((*stream).chunk_size);
            (*stream).readbuf = (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                __zend_realloc(
                    (*stream).readbuf as *mut ::core::ffi::c_void,
                    (*stream).readbuflen,
                )
            } else {
                _erealloc(
                    (*stream).readbuf as *mut ::core::ffi::c_void,
                    (*stream).readbuflen,
                )
            }) as *mut ::core::ffi::c_uchar;
        }
        loop {
            bucket = (*inp).head;
            if php_zend_type_core::ptr_is_absent(bucket.is_null()) {
                break;
            }
            memcpy(
                (*stream).readbuf.offset((*stream).writepos as isize) as *mut ::core::ffi::c_void,
                (*bucket).buf as *const ::core::ffi::c_void,
                (*bucket).buflen,
            );
            (*stream).writepos = ((*stream).writepos as size_t).wrapping_add((*bucket).buflen)
                as zend_off_t as zend_off_t;
            php_stream_bucket_unlink(bucket);
            php_stream_bucket_delref(bucket);
        }
    } else if chain == &raw mut (*stream).writefilters {
        loop {
            bucket = (*inp).head;
            if php_zend_type_core::ptr_is_absent(bucket.is_null()) {
                break;
            }
            let mut count: ssize_t = (*(*stream).ops).write.expect("non-null function pointer")(
                stream,
                (*bucket).buf,
                (*bucket).buflen,
            );
            if php_zend_type_core::value_is_positive(count) {
                (*stream).position = ((*stream).position as ::core::ffi::c_long
                    + count as ::core::ffi::c_long)
                    as zend_off_t;
            }
            php_stream_bucket_unlink(bucket);
            php_stream_bucket_delref(bucket);
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_filter_remove(
    mut filter: *mut php_stream_filter,
    mut call_dtor: bool,
) -> *mut php_stream_filter {
    if php_zend_type_core::ptr_is_present((*filter).prev.is_null()) {
        (*(*filter).prev).next = (*filter).next;
    } else {
        (*(*filter).chain).head = (*filter).next;
    }
    if php_zend_type_core::ptr_is_present((*filter).next.is_null()) {
        (*(*filter).next).prev = (*filter).prev;
    } else {
        (*(*filter).chain).tail = (*filter).prev;
    }
    if php_zend_type_core::ptr_is_present((*filter).res.is_null()) {
        zend_list_delete((*filter).res);
    }
    if call_dtor {
        php_stream_filter_free(filter);
        return ::core::ptr::null_mut::<php_stream_filter>();
    }
    return filter;
}
pub const PHP_STREAM_FLAG_NO_READ_FILTER_REMOVE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_WRITE_FILTER_REMOVE: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PSFS_FLAG_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PSFS_FLAG_FLUSH_CLOSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
