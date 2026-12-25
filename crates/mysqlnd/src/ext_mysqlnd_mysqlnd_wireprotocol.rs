extern "C" {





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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn getpid() -> __pid_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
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
    static mut mysqlnd_global_stats: *mut MYSQLND_STATS;
    static mut mysqlnd_globals: zend_mysqlnd_globals;
    static mysqlnd_out_of_sync: *const ::core::ffi::c_char;
    static mysqlnd_server_gone: *const ::core::ffi::c_char;
    static mut mysqlnd_ps_fetch_functions: [st_mysqlnd_perm_bind; 256];
    fn ps_fetch_from_1_to_8_bytes(
        zv: *mut zval,
        field: *const MYSQLND_FIELD,
        pack_len: ::core::ffi::c_uint,
        row: *mut *const zend_uchar,
        byte_count: ::core::ffi::c_uint,
    );
    static mut mysqlnd_mysqlnd_object_factory_methods: st_mysqlnd_object_factory_methods;
    static mut mysqlnd_allocator: st_mysqlnd_allocator_methods;
}
pub type size_t = usize;
pub type __int8_t = i8;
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
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int8_t = __int8_t;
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
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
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
pub type func_status = ::core::ffi::c_uint;
pub const FAIL: func_status = 1;
pub const PASS: func_status = 0;
pub type enum_func_status = func_status;
pub type mysqlnd_query_type = ::core::ffi::c_uint;
pub const QUERY_LOAD_LOCAL: mysqlnd_query_type = 2;
pub const QUERY_SELECT: mysqlnd_query_type = 1;
pub const QUERY_UPSERT: mysqlnd_query_type = 0;
pub type enum_mysqlnd_query_type = mysqlnd_query_type;
pub type mysqlnd_res_type = ::core::ffi::c_uint;
pub const MYSQLND_RES_PS_UNBUF: mysqlnd_res_type = 3;
pub const MYSQLND_RES_PS_BUF: mysqlnd_res_type = 2;
pub const MYSQLND_RES_NORMAL: mysqlnd_res_type = 1;
pub type enum_mysqlnd_res_type = mysqlnd_res_type;
pub type mysqlnd_send_execute_type = ::core::ffi::c_uint;
pub const MYSQLND_SEND_EXECUTE_EXPLICIT: mysqlnd_send_execute_type = 1;
pub const MYSQLND_SEND_EXECUTE_IMPLICIT: mysqlnd_send_execute_type = 0;
pub type enum_mysqlnd_send_execute_type = mysqlnd_send_execute_type;
pub type mysqlnd_parse_exec_response_type = ::core::ffi::c_uint;
pub const MYSQLND_PARSE_EXEC_RESPONSE_EXPLICIT: mysqlnd_parse_exec_response_type = 3;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_OUT_VARIABLES: mysqlnd_parse_exec_response_type = 2;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_NEXT_RESULT: mysqlnd_parse_exec_response_type = 1;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT: mysqlnd_parse_exec_response_type = 0;
pub type enum_mysqlnd_parse_exec_response_type = mysqlnd_parse_exec_response_type;
pub type mysqlnd_client_option = ::core::ffi::c_uint;
pub const MYSQLND_OPT_AUTH_PROTOCOL: mysqlnd_client_option = 211;
pub const MYSQLND_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 210;
pub const MYSQLND_OPT_SSL_PASSPHRASE: mysqlnd_client_option = 209;
pub const MYSQLND_OPT_SSL_CIPHER: mysqlnd_client_option = 208;
pub const MYSQLND_OPT_SSL_CAPATH: mysqlnd_client_option = 207;
pub const MYSQLND_OPT_SSL_CA: mysqlnd_client_option = 206;
pub const MYSQLND_OPT_SSL_CERT: mysqlnd_client_option = 205;
pub const MYSQLND_OPT_SSL_KEY: mysqlnd_client_option = 204;
pub const MYSQLND_OPT_NET_READ_BUFFER_SIZE: mysqlnd_client_option = 203;
pub const MYSQLND_OPT_NET_CMD_BUFFER_SIZE: mysqlnd_client_option = 202;
pub const MYSQLND_OPT_INT_AND_FLOAT_NATIVE: mysqlnd_client_option = 201;
pub const MYSQLND_DEPRECATED_ENUM1: mysqlnd_client_option = 200;
pub const MYSQL_OPT_LOAD_DATA_LOCAL_DIR: mysqlnd_client_option = 43;
pub const MYSQL_OPT_SSL_MODE: mysqlnd_client_option = 42;
pub const MYSQL_OPT_TLS_VERSION: mysqlnd_client_option = 41;
pub const MYSQL_OPT_NET_BUFFER_LENGTH: mysqlnd_client_option = 40;
pub const MYSQL_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 39;
pub const MYSQL_OPT_SSL_ENFORCE: mysqlnd_client_option = 38;
pub const MYSQL_OPT_CAN_HANDLE_EXPIRED_PASSWORDS: mysqlnd_client_option = 37;
pub const MYSQL_ENABLE_CLEARTEXT_PLUGIN: mysqlnd_client_option = 36;
pub const MYSQL_SERVER_PUBLIC_KEY: mysqlnd_client_option = 35;
pub const MYSQL_OPT_CONNECT_ATTR_DELETE: mysqlnd_client_option = 34;
pub const MYSQL_OPT_CONNECT_ATTR_ADD: mysqlnd_client_option = 33;
pub const MYSQL_OPT_CONNECT_ATTR_RESET: mysqlnd_client_option = 32;
pub const MYSQL_OPT_SSL_CRLPATH: mysqlnd_client_option = 31;
pub const MYSQL_OPT_SSL_CRL: mysqlnd_client_option = 30;
pub const MYSQL_OPT_SSL_CIPHER: mysqlnd_client_option = 29;
pub const MYSQL_OPT_SSL_CAPATH: mysqlnd_client_option = 28;
pub const MYSQL_OPT_SSL_CA: mysqlnd_client_option = 27;
pub const MYSQL_OPT_SSL_CERT: mysqlnd_client_option = 26;
pub const MYSQL_OPT_SSL_KEY: mysqlnd_client_option = 25;
pub const MYSQL_OPT_BIND: mysqlnd_client_option = 24;
pub const MYSQL_DEFAULT_AUTH: mysqlnd_client_option = 23;
pub const MYSQL_PLUGIN_DIR: mysqlnd_client_option = 22;
pub const MYSQL_OPT_SSL_VERIFY_SERVER_CERT: mysqlnd_client_option = 21;
pub const MYSQL_OPT_RECONNECT: mysqlnd_client_option = 20;
pub const MYSQL_REPORT_DATA_TRUNCATION: mysqlnd_client_option = 19;
pub const MYSQL_SECURE_AUTH: mysqlnd_client_option = 18;
pub const MYSQL_SET_CLIENT_IP: mysqlnd_client_option = 17;
pub const MYSQL_OPT_GUESS_CONNECTION: mysqlnd_client_option = 16;
pub const MYSQL_OPT_USE_EMBEDDED_CONNECTION: mysqlnd_client_option = 15;
pub const MYSQL_OPT_USE_REMOTE_CONNECTION: mysqlnd_client_option = 14;
pub const MYSQL_OPT_USE_RESULT: mysqlnd_client_option = 13;
pub const MYSQL_OPT_WRITE_TIMEOUT: mysqlnd_client_option = 12;
pub const MYSQL_OPT_READ_TIMEOUT: mysqlnd_client_option = 11;
pub const MYSQL_SHARED_MEMORY_BASE_NAME: mysqlnd_client_option = 10;
pub const MYSQL_OPT_PROTOCOL: mysqlnd_client_option = 9;
pub const MYSQL_OPT_LOCAL_INFILE: mysqlnd_client_option = 8;
pub const MYSQL_SET_CHARSET_NAME: mysqlnd_client_option = 7;
pub const MYSQL_SET_CHARSET_DIR: mysqlnd_client_option = 6;
pub const MYSQL_READ_DEFAULT_GROUP: mysqlnd_client_option = 5;
pub const MYSQL_READ_DEFAULT_FILE: mysqlnd_client_option = 4;
pub const MYSQL_INIT_COMMAND: mysqlnd_client_option = 3;
pub const MYSQL_OPT_NAMED_PIPE: mysqlnd_client_option = 2;
pub const MYSQL_OPT_COMPRESS: mysqlnd_client_option = 1;
pub const MYSQL_OPT_CONNECT_TIMEOUT: mysqlnd_client_option = 0;
pub type enum_mysqlnd_client_option = mysqlnd_client_option;
pub type mysqlnd_session_protocol_type = ::core::ffi::c_uint;
pub const MYSQL_PROTOCOL_LAST: mysqlnd_session_protocol_type = 5;
pub const MYSQL_PROTOCOL_MEMORY: mysqlnd_session_protocol_type = 4;
pub const MYSQL_PROTOCOL_PIPE: mysqlnd_session_protocol_type = 3;
pub const MYSQL_PROTOCOL_SOCKET: mysqlnd_session_protocol_type = 2;
pub const MYSQL_PROTOCOL_TCP: mysqlnd_session_protocol_type = 1;
pub const MYSQL_PROTOCOL_DEFAULT: mysqlnd_session_protocol_type = 0;
pub type enum_mysqlnd_session_protocol_type = mysqlnd_session_protocol_type;
pub type mysqlnd_field_types = ::core::ffi::c_uint;
pub const MYSQL_TYPE_GEOMETRY: mysqlnd_field_types = 255;
pub const MYSQL_TYPE_STRING: mysqlnd_field_types = 254;
pub const MYSQL_TYPE_VAR_STRING: mysqlnd_field_types = 253;
pub const MYSQL_TYPE_BLOB: mysqlnd_field_types = 252;
pub const MYSQL_TYPE_LONG_BLOB: mysqlnd_field_types = 251;
pub const MYSQL_TYPE_MEDIUM_BLOB: mysqlnd_field_types = 250;
pub const MYSQL_TYPE_TINY_BLOB: mysqlnd_field_types = 249;
pub const MYSQL_TYPE_SET: mysqlnd_field_types = 248;
pub const MYSQL_TYPE_ENUM: mysqlnd_field_types = 247;
pub const MYSQL_TYPE_NEWDECIMAL: mysqlnd_field_types = 246;
pub const MYSQL_TYPE_JSON: mysqlnd_field_types = 245;
pub const MYSQL_TYPE_VECTOR: mysqlnd_field_types = 242;
pub const MYSQL_TYPE_BIT: mysqlnd_field_types = 16;
pub const MYSQL_TYPE_VARCHAR: mysqlnd_field_types = 15;
pub const MYSQL_TYPE_NEWDATE: mysqlnd_field_types = 14;
pub const MYSQL_TYPE_YEAR: mysqlnd_field_types = 13;
pub const MYSQL_TYPE_DATETIME: mysqlnd_field_types = 12;
pub const MYSQL_TYPE_TIME: mysqlnd_field_types = 11;
pub const MYSQL_TYPE_DATE: mysqlnd_field_types = 10;
pub const MYSQL_TYPE_INT24: mysqlnd_field_types = 9;
pub const MYSQL_TYPE_LONGLONG: mysqlnd_field_types = 8;
pub const MYSQL_TYPE_TIMESTAMP: mysqlnd_field_types = 7;
pub const MYSQL_TYPE_NULL: mysqlnd_field_types = 6;
pub const MYSQL_TYPE_DOUBLE: mysqlnd_field_types = 5;
pub const MYSQL_TYPE_FLOAT: mysqlnd_field_types = 4;
pub const MYSQL_TYPE_LONG: mysqlnd_field_types = 3;
pub const MYSQL_TYPE_SHORT: mysqlnd_field_types = 2;
pub const MYSQL_TYPE_TINY: mysqlnd_field_types = 1;
pub const MYSQL_TYPE_DECIMAL: mysqlnd_field_types = 0;
pub type enum_mysqlnd_field_types = mysqlnd_field_types;
pub type mysqlnd_server_option = ::core::ffi::c_uint;
pub const MYSQL_OPTION_MULTI_STATEMENTS_OFF: mysqlnd_server_option = 1;
pub const MYSQL_OPTION_MULTI_STATEMENTS_ON: mysqlnd_server_option = 0;
pub type enum_mysqlnd_server_option = mysqlnd_server_option;
pub type mysqlnd_connection_state = ::core::ffi::c_uint;
pub const CONN_QUIT_SENT: mysqlnd_connection_state = 6;
pub const CONN_NEXT_RESULT_PENDING: mysqlnd_connection_state = 5;
pub const CONN_FETCHING_DATA: mysqlnd_connection_state = 4;
pub const CONN_SENDING_LOAD_DATA: mysqlnd_connection_state = 3;
pub const CONN_QUERY_SENT: mysqlnd_connection_state = 2;
pub const CONN_READY: mysqlnd_connection_state = 1;
pub const CONN_ALLOCED: mysqlnd_connection_state = 0;
pub type mysqlnd_stmt_state = ::core::ffi::c_uint;
pub const MYSQLND_STMT_USER_FETCHING: mysqlnd_stmt_state = 5;
pub const MYSQLND_STMT_USE_OR_STORE_CALLED: mysqlnd_stmt_state = 4;
pub const MYSQLND_STMT_WAITING_USE_OR_STORE: mysqlnd_stmt_state = 3;
pub const MYSQLND_STMT_EXECUTED: mysqlnd_stmt_state = 2;
pub const MYSQLND_STMT_PREPARED: mysqlnd_stmt_state = 1;
pub const MYSQLND_STMT_INITTED: mysqlnd_stmt_state = 0;
pub type enum_mysqlnd_stmt_state = mysqlnd_stmt_state;
pub type param_bind_flags = ::core::ffi::c_uint;
pub const MYSQLND_PARAM_BIND_BLOB_USED: param_bind_flags = 1;
pub type enum_param_bind_flags = param_bind_flags;
pub type mysqlnd_stmt_attr = ::core::ffi::c_uint;
pub const STMT_ATTR_CURSOR_TYPE: mysqlnd_stmt_attr = 1;
pub const STMT_ATTR_UPDATE_MAX_LENGTH: mysqlnd_stmt_attr = 0;
pub type mysqlnd_connection_close_type = ::core::ffi::c_uint;
pub const MYSQLND_CLOSE_LAST: mysqlnd_connection_close_type = 3;
pub const MYSQLND_CLOSE_DISCONNECTED: mysqlnd_connection_close_type = 2;
pub const MYSQLND_CLOSE_IMPLICIT: mysqlnd_connection_close_type = 1;
pub const MYSQLND_CLOSE_EXPLICIT: mysqlnd_connection_close_type = 0;
pub type enum_connection_close_type = mysqlnd_connection_close_type;
pub type mysqlnd_collected_stats = ::core::ffi::c_uint;
pub const STAT_LAST: mysqlnd_collected_stats = 163;
pub const STAT_BYTES_RECEIVED_PURE_DATA_PS: mysqlnd_collected_stats = 162;
pub const STAT_BYTES_RECEIVED_PURE_DATA_TEXT: mysqlnd_collected_stats = 161;
pub const STAT_COM_DAEMON: mysqlnd_collected_stats = 160;
pub const STAT_COM_STMT_FETCH: mysqlnd_collected_stats = 159;
pub const STAT_COM_SET_OPTION: mysqlnd_collected_stats = 158;
pub const STAT_COM_STMT_RESET: mysqlnd_collected_stats = 157;
pub const STAT_COM_STMT_CLOSE: mysqlnd_collected_stats = 156;
pub const STAT_COM_STMT_SEND_LONG_DATA: mysqlnd_collected_stats = 155;
pub const STAT_COM_STMT_EXECUTE: mysqlnd_collected_stats = 154;
pub const STAT_COM_STMT_PREPARE: mysqlnd_collected_stats = 153;
pub const STAT_COM_REGISTER_SLAVE: mysqlnd_collected_stats = 152;
pub const STAT_COM_CONNECT_OUT: mysqlnd_collected_stats = 151;
pub const STAT_COM_TABLE_DUMP: mysqlnd_collected_stats = 150;
pub const STAT_COM_BINLOG_DUMP: mysqlnd_collected_stats = 149;
pub const STAT_COM_CHANGE_USER: mysqlnd_collected_stats = 148;
pub const STAT_COM_DELAYED_INSERT: mysqlnd_collected_stats = 147;
pub const STAT_COM_TIME: mysqlnd_collected_stats = 146;
pub const STAT_COM_PING: mysqlnd_collected_stats = 145;
pub const STAT_COM_DEBUG: mysqlnd_collected_stats = 144;
pub const STAT_COM_PROCESS_KILL: mysqlnd_collected_stats = 143;
pub const STAT_COM_CONNECT: mysqlnd_collected_stats = 142;
pub const STAT_COM_PROCESS_INFO: mysqlnd_collected_stats = 141;
pub const STAT_COM_STATISTICS: mysqlnd_collected_stats = 140;
pub const STAT_COM_SHUTDOWN: mysqlnd_collected_stats = 139;
pub const STAT_COM_REFRESH: mysqlnd_collected_stats = 138;
pub const STAT_COM_DROP_DB: mysqlnd_collected_stats = 137;
pub const STAT_COM_CREATE_DB: mysqlnd_collected_stats = 136;
pub const STAT_COM_FIELD_LIST: mysqlnd_collected_stats = 135;
pub const STAT_COM_QUERY: mysqlnd_collected_stats = 134;
pub const STAT_COM_INIT_DB: mysqlnd_collected_stats = 133;
pub const STAT_COM_QUIT: mysqlnd_collected_stats = 132;
pub const STAT_INIT_COMMAND_FAILED_COUNT: mysqlnd_collected_stats = 131;
pub const STAT_INIT_COMMAND_EXECUTED_COUNT: mysqlnd_collected_stats = 130;
pub const STAT_BINARY_TYPE_FETCHED_OTHER: mysqlnd_collected_stats = 129;
pub const STAT_BINARY_TYPE_FETCHED_GEOMETRY: mysqlnd_collected_stats = 128;
pub const STAT_BINARY_TYPE_FETCHED_SET: mysqlnd_collected_stats = 127;
pub const STAT_BINARY_TYPE_FETCHED_ENUM: mysqlnd_collected_stats = 126;
pub const STAT_BINARY_TYPE_FETCHED_BLOB: mysqlnd_collected_stats = 125;
pub const STAT_BINARY_TYPE_FETCHED_STRING: mysqlnd_collected_stats = 124;
pub const STAT_BINARY_TYPE_FETCHED_TIMESTAMP: mysqlnd_collected_stats = 123;
pub const STAT_BINARY_TYPE_FETCHED_DATETIME: mysqlnd_collected_stats = 122;
pub const STAT_BINARY_TYPE_FETCHED_TIME: mysqlnd_collected_stats = 121;
pub const STAT_BINARY_TYPE_FETCHED_YEAR: mysqlnd_collected_stats = 120;
pub const STAT_BINARY_TYPE_FETCHED_DATE: mysqlnd_collected_stats = 119;
pub const STAT_BINARY_TYPE_FETCHED_DOUBLE: mysqlnd_collected_stats = 118;
pub const STAT_BINARY_TYPE_FETCHED_FLOAT: mysqlnd_collected_stats = 117;
pub const STAT_BINARY_TYPE_FETCHED_DECIMAL: mysqlnd_collected_stats = 116;
pub const STAT_BINARY_TYPE_FETCHED_INT64: mysqlnd_collected_stats = 115;
pub const STAT_BINARY_TYPE_FETCHED_INT32: mysqlnd_collected_stats = 114;
pub const STAT_BINARY_TYPE_FETCHED_INT24: mysqlnd_collected_stats = 113;
pub const STAT_BINARY_TYPE_FETCHED_INT16: mysqlnd_collected_stats = 112;
pub const STAT_BINARY_TYPE_FETCHED_INT8: mysqlnd_collected_stats = 111;
pub const STAT_BINARY_TYPE_FETCHED_BIT: mysqlnd_collected_stats = 110;
pub const STAT_BINARY_TYPE_FETCHED_NULL: mysqlnd_collected_stats = 109;
pub const STAT_TEXT_TYPE_FETCHED_OTHER: mysqlnd_collected_stats = 108;
pub const STAT_TEXT_TYPE_FETCHED_GEOMETRY: mysqlnd_collected_stats = 107;
pub const STAT_TEXT_TYPE_FETCHED_SET: mysqlnd_collected_stats = 106;
pub const STAT_TEXT_TYPE_FETCHED_ENUM: mysqlnd_collected_stats = 105;
pub const STAT_TEXT_TYPE_FETCHED_BLOB: mysqlnd_collected_stats = 104;
pub const STAT_TEXT_TYPE_FETCHED_JSON: mysqlnd_collected_stats = 103;
pub const STAT_TEXT_TYPE_FETCHED_STRING: mysqlnd_collected_stats = 102;
pub const STAT_TEXT_TYPE_FETCHED_TIMESTAMP: mysqlnd_collected_stats = 101;
pub const STAT_TEXT_TYPE_FETCHED_DATETIME: mysqlnd_collected_stats = 100;
pub const STAT_TEXT_TYPE_FETCHED_TIME: mysqlnd_collected_stats = 99;
pub const STAT_TEXT_TYPE_FETCHED_YEAR: mysqlnd_collected_stats = 98;
pub const STAT_TEXT_TYPE_FETCHED_DATE: mysqlnd_collected_stats = 97;
pub const STAT_TEXT_TYPE_FETCHED_DOUBLE: mysqlnd_collected_stats = 96;
pub const STAT_TEXT_TYPE_FETCHED_FLOAT: mysqlnd_collected_stats = 95;
pub const STAT_TEXT_TYPE_FETCHED_DECIMAL: mysqlnd_collected_stats = 94;
pub const STAT_TEXT_TYPE_FETCHED_INT64: mysqlnd_collected_stats = 93;
pub const STAT_TEXT_TYPE_FETCHED_INT32: mysqlnd_collected_stats = 92;
pub const STAT_TEXT_TYPE_FETCHED_INT24: mysqlnd_collected_stats = 91;
pub const STAT_TEXT_TYPE_FETCHED_INT16: mysqlnd_collected_stats = 90;
pub const STAT_TEXT_TYPE_FETCHED_INT8: mysqlnd_collected_stats = 89;
pub const STAT_TEXT_TYPE_FETCHED_BIT: mysqlnd_collected_stats = 88;
pub const STAT_TEXT_TYPE_FETCHED_NULL: mysqlnd_collected_stats = 87;
pub const STAT_MEM_DUP_COUNT: mysqlnd_collected_stats = 86;
pub const STAT_MEM_EDUP_COUNT: mysqlnd_collected_stats = 85;
pub const STAT_MEM_STRDUP_COUNT: mysqlnd_collected_stats = 84;
pub const STAT_MEM_ESTRDUP_COUNT: mysqlnd_collected_stats = 83;
pub const STAT_MEM_STRNDUP_COUNT: mysqlnd_collected_stats = 82;
pub const STAT_MEM_ESTRNDUP_COUNT: mysqlnd_collected_stats = 81;
pub const STAT_MEM_FREE_AMOUNT: mysqlnd_collected_stats = 80;
pub const STAT_MEM_FREE_COUNT: mysqlnd_collected_stats = 79;
pub const STAT_MEM_REALLOC_AMOUNT: mysqlnd_collected_stats = 78;
pub const STAT_MEM_REALLOC_COUNT: mysqlnd_collected_stats = 77;
pub const STAT_MEM_CALLOC_AMOUNT: mysqlnd_collected_stats = 76;
pub const STAT_MEM_CALLOC_COUNT: mysqlnd_collected_stats = 75;
pub const STAT_MEM_MALLOC_AMOUNT: mysqlnd_collected_stats = 74;
pub const STAT_MEM_MALLOC_COUNT: mysqlnd_collected_stats = 73;
pub const STAT_MEM_EFREE_AMOUNT: mysqlnd_collected_stats = 72;
pub const STAT_MEM_EFREE_COUNT: mysqlnd_collected_stats = 71;
pub const STAT_MEM_EREALLOC_AMOUNT: mysqlnd_collected_stats = 70;
pub const STAT_MEM_EREALLOC_COUNT: mysqlnd_collected_stats = 69;
pub const STAT_MEM_ECALLOC_AMOUNT: mysqlnd_collected_stats = 68;
pub const STAT_MEM_ECALLOC_COUNT: mysqlnd_collected_stats = 67;
pub const STAT_MEM_EMALLOC_AMOUNT: mysqlnd_collected_stats = 66;
pub const STAT_MEM_EMALLOC_COUNT: mysqlnd_collected_stats = 65;
pub const STAT_STMT_CLOSE_IMPLICIT: mysqlnd_collected_stats = 64;
pub const STAT_STMT_CLOSE_EXPLICIT: mysqlnd_collected_stats = 63;
pub const STAT_FREE_RESULT_IMPLICIT: mysqlnd_collected_stats = 62;
pub const STAT_FREE_RESULT_EXPLICIT: mysqlnd_collected_stats = 61;
pub const STAT_CLOSE_IN_MIDDLE: mysqlnd_collected_stats = 60;
pub const STAT_CLOSE_DISCONNECT: mysqlnd_collected_stats = 59;
pub const STAT_CLOSE_IMPLICIT: mysqlnd_collected_stats = 58;
pub const STAT_CLOSE_EXPLICIT: mysqlnd_collected_stats = 57;
pub const STAT_OPENED_PERSISTENT_CONNECTIONS: mysqlnd_collected_stats = 56;
pub const STAT_OPENED_CONNECTIONS: mysqlnd_collected_stats = 55;
pub const STAT_PCONNECT_SUCCESS: mysqlnd_collected_stats = 54;
pub const STAT_RECONNECT: mysqlnd_collected_stats = 53;
pub const STAT_CONNECT_REUSED: mysqlnd_collected_stats = 52;
pub const STAT_CONNECT_FAILURE: mysqlnd_collected_stats = 51;
pub const STAT_CONNECT_SUCCESS: mysqlnd_collected_stats = 50;
pub const STAT_CMD_BUFFER_TOO_SMALL: mysqlnd_collected_stats = 49;
pub const STAT_COPY_ON_WRITE_PERFORMED: mysqlnd_collected_stats = 48;
pub const STAT_COPY_ON_WRITE_SAVED: mysqlnd_collected_stats = 47;
pub const STAT_ROWS_SKIPPED_PS: mysqlnd_collected_stats = 46;
pub const STAT_ROWS_SKIPPED_NORMAL: mysqlnd_collected_stats = 45;
pub const STAT_ROWS_AFFECTED_PS: mysqlnd_collected_stats = 44;
pub const STAT_ROWS_AFFECTED_NORMAL: mysqlnd_collected_stats = 43;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_CURSOR: mysqlnd_collected_stats = 42;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_UNBUF: mysqlnd_collected_stats = 41;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_BUF: mysqlnd_collected_stats = 40;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_NORMAL_UNBUF: mysqlnd_collected_stats = 39;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_NORMAL_BUF: mysqlnd_collected_stats = 38;
pub const STAT_ROWS_BUFFERED_FROM_CLIENT_PS: mysqlnd_collected_stats = 37;
pub const STAT_ROWS_BUFFERED_FROM_CLIENT_NORMAL: mysqlnd_collected_stats = 36;
pub const STAT_ROWS_FETCHED_FROM_SERVER_PS: mysqlnd_collected_stats = 35;
pub const STAT_ROWS_FETCHED_FROM_SERVER_NORMAL: mysqlnd_collected_stats = 34;
pub const STAT_PS_PREPARED_ONCE_USED: mysqlnd_collected_stats = 33;
pub const STAT_PS_PREPARED_NEVER_EXECUTED: mysqlnd_collected_stats = 32;
pub const STAT_FLUSHED_PS_SETS: mysqlnd_collected_stats = 31;
pub const STAT_FLUSHED_NORMAL_SETS: mysqlnd_collected_stats = 30;
pub const STAT_PS_UNBUFFERED_SETS: mysqlnd_collected_stats = 29;
pub const STAT_PS_BUFFERED_SETS: mysqlnd_collected_stats = 28;
pub const STAT_UNBUFFERED_SETS: mysqlnd_collected_stats = 27;
pub const STAT_BUFFERED_SETS: mysqlnd_collected_stats = 26;
pub const STAT_QUERY_WAS_SLOW: mysqlnd_collected_stats = 25;
pub const STAT_BAD_INDEX_USED: mysqlnd_collected_stats = 24;
pub const STAT_NO_INDEX_USED: mysqlnd_collected_stats = 23;
pub const STAT_NON_RSET_QUERY: mysqlnd_collected_stats = 22;
pub const STAT_RSET_QUERY: mysqlnd_collected_stats = 21;
pub const STAT_PACKETS_RECEIVED_CHANGE_USER: mysqlnd_collected_stats = 20;
pub const STAT_PACKETS_RECEIVED_PREPARE_RESPONSE: mysqlnd_collected_stats = 19;
pub const STAT_PACKETS_RECEIVED_RSET_ROW: mysqlnd_collected_stats = 18;
pub const STAT_PACKETS_RECEIVED_RSET_FIELD_META: mysqlnd_collected_stats = 17;
pub const STAT_PACKETS_RECEIVED_RSET_HEADER: mysqlnd_collected_stats = 16;
pub const STAT_PACKETS_RECEIVED_EOF: mysqlnd_collected_stats = 15;
pub const STAT_PACKETS_RECEIVED_OK: mysqlnd_collected_stats = 14;
pub const STAT_PACKETS_SENT_CMD: mysqlnd_collected_stats = 13;
pub const STAT_BYTES_RECEIVED_CHANGE_USER: mysqlnd_collected_stats = 12;
pub const STAT_BYTES_RECEIVED_PREPARE_RESPONSE: mysqlnd_collected_stats = 11;
pub const STAT_BYTES_RECEIVED_RSET_ROW: mysqlnd_collected_stats = 10;
pub const STAT_BYTES_RECEIVED_RSET_FIELD_META: mysqlnd_collected_stats = 9;
pub const STAT_BYTES_RECEIVED_RSET_HEADER: mysqlnd_collected_stats = 8;
pub const STAT_BYTES_RECEIVED_EOF: mysqlnd_collected_stats = 7;
pub const STAT_BYTES_RECEIVED_OK: mysqlnd_collected_stats = 6;
pub const STAT_PROTOCOL_OVERHEAD_OUT: mysqlnd_collected_stats = 5;
pub const STAT_PROTOCOL_OVERHEAD_IN: mysqlnd_collected_stats = 4;
pub const STAT_PACKETS_RECEIVED: mysqlnd_collected_stats = 3;
pub const STAT_PACKETS_SENT: mysqlnd_collected_stats = 2;
pub const STAT_BYTES_RECEIVED: mysqlnd_collected_stats = 1;
pub const STAT_BYTES_SENT: mysqlnd_collected_stats = 0;
pub type enum_mysqlnd_collected_stats = mysqlnd_collected_stats;
pub type mysqlnd_packet_type = ::core::ffi::c_uint;
pub const PROT_LAST: mysqlnd_packet_type = 16;
pub const PROT_CACHED_SHA2_RESULT_PACKET: mysqlnd_packet_type = 15;
pub const PROT_SHA256_PK_REQUEST_RESPONSE_PACKET: mysqlnd_packet_type = 14;
pub const PROT_SHA256_PK_REQUEST_PACKET: mysqlnd_packet_type = 13;
pub const PROT_CHG_USER_RESP_PACKET: mysqlnd_packet_type = 12;
pub const PROT_PREPARE_RESP_PACKET: mysqlnd_packet_type = 11;
pub const PROT_STATS_PACKET: mysqlnd_packet_type = 10;
pub const PROT_ROW_PACKET: mysqlnd_packet_type = 9;
pub const PROT_RSET_FLD_PACKET: mysqlnd_packet_type = 8;
pub const PROT_RSET_HEADER_PACKET: mysqlnd_packet_type = 7;
pub const PROT_CMD_PACKET: mysqlnd_packet_type = 6;
pub const PROT_EOF_PACKET: mysqlnd_packet_type = 5;
pub const PROT_OK_PACKET: mysqlnd_packet_type = 4;
pub const PROT_CHANGE_AUTH_RESP_PACKET: mysqlnd_packet_type = 3;
pub const PROT_AUTH_RESP_PACKET: mysqlnd_packet_type = 2;
pub const PROT_AUTH_PACKET: mysqlnd_packet_type = 1;
pub const PROT_GREET_PACKET: mysqlnd_packet_type = 0;
pub type php_mysqlnd_server_command = ::core::ffi::c_uint;
pub const COM_HANDSHAKE: php_mysqlnd_server_command = 242;
pub const COM_ENABLE_SSL: php_mysqlnd_server_command = 241;
pub const COM_REAP_RESULT: php_mysqlnd_server_command = 240;
pub const COM_END: php_mysqlnd_server_command = 33;
pub const COM_STMT_EXECUTE_BATCH: php_mysqlnd_server_command = 32;
pub const COM_RESET_CONNECTION: php_mysqlnd_server_command = 31;
pub const COM_BINLOG_DUMP_GTID: php_mysqlnd_server_command = 30;
pub const COM_DAEMON: php_mysqlnd_server_command = 29;
pub const COM_STMT_FETCH: php_mysqlnd_server_command = 28;
pub const COM_SET_OPTION: php_mysqlnd_server_command = 27;
pub const COM_STMT_RESET: php_mysqlnd_server_command = 26;
pub const COM_STMT_CLOSE: php_mysqlnd_server_command = 25;
pub const COM_STMT_SEND_LONG_DATA: php_mysqlnd_server_command = 24;
pub const COM_STMT_EXECUTE: php_mysqlnd_server_command = 23;
pub const COM_STMT_PREPARE: php_mysqlnd_server_command = 22;
pub const COM_REGISTER_SLAVE: php_mysqlnd_server_command = 21;
pub const COM_CONNECT_OUT: php_mysqlnd_server_command = 20;
pub const COM_TABLE_DUMP: php_mysqlnd_server_command = 19;
pub const COM_BINLOG_DUMP: php_mysqlnd_server_command = 18;
pub const COM_CHANGE_USER: php_mysqlnd_server_command = 17;
pub const COM_DELAYED_INSERT: php_mysqlnd_server_command = 16;
pub const COM_TIME: php_mysqlnd_server_command = 15;
pub const COM_PING: php_mysqlnd_server_command = 14;
pub const COM_DEBUG: php_mysqlnd_server_command = 13;
pub const COM_PROCESS_KILL: php_mysqlnd_server_command = 12;
pub const COM_CONNECT: php_mysqlnd_server_command = 11;
pub const COM_PROCESS_INFO: php_mysqlnd_server_command = 10;
pub const COM_STATISTICS: php_mysqlnd_server_command = 9;
pub const COM_SHUTDOWN: php_mysqlnd_server_command = 8;
pub const COM_REFRESH: php_mysqlnd_server_command = 7;
pub const COM_DROP_DB: php_mysqlnd_server_command = 6;
pub const COM_CREATE_DB: php_mysqlnd_server_command = 5;
pub const COM_FIELD_LIST: php_mysqlnd_server_command = 4;
pub const COM_QUERY: php_mysqlnd_server_command = 3;
pub const COM_INIT_DB: php_mysqlnd_server_command = 2;
pub const COM_QUIT: php_mysqlnd_server_command = 1;
pub const COM_SLEEP: php_mysqlnd_server_command = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_const_string {
    pub s: *const ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_CSTRING = st_mysqlnd_const_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_memory_pool {
    pub arena: *mut zend_arena,
    pub checkpoint: *mut ::core::ffi::c_void,
    pub get_chunk:
        Option<unsafe extern "C" fn(*mut MYSQLND_MEMORY_POOL, size_t) -> *mut ::core::ffi::c_void>,
}
pub type MYSQLND_MEMORY_POOL = st_mysqlnd_memory_pool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_row_buffer {
    pub ptr: *mut ::core::ffi::c_void,
    pub size: size_t,
}
pub type MYSQLND_ROW_BUFFER = st_mysqlnd_row_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_cmd_buffer {
    pub buffer: *mut zend_uchar,
    pub length: size_t,
}
pub type MYSQLND_CMD_BUFFER = st_mysqlnd_cmd_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_field {
    pub sname: *mut zend_string,
    pub is_numeric: bool,
    pub num_key: zend_ulong,
    pub name: *const ::core::ffi::c_char,
    pub org_name: *const ::core::ffi::c_char,
    pub table: *const ::core::ffi::c_char,
    pub org_table: *const ::core::ffi::c_char,
    pub db: *const ::core::ffi::c_char,
    pub catalog: *const ::core::ffi::c_char,
    pub def: *mut ::core::ffi::c_char,
    pub length: zend_ulong,
    pub name_length: ::core::ffi::c_uint,
    pub org_name_length: ::core::ffi::c_uint,
    pub table_length: ::core::ffi::c_uint,
    pub org_table_length: ::core::ffi::c_uint,
    pub db_length: ::core::ffi::c_uint,
    pub catalog_length: ::core::ffi::c_uint,
    pub def_length: ::core::ffi::c_uint,
    pub flags: ::core::ffi::c_uint,
    pub decimals: ::core::ffi::c_uint,
    pub charsetnr: ::core::ffi::c_uint,
    pub type_0: mysqlnd_field_types,
    pub root: *mut ::core::ffi::c_char,
    pub root_len: size_t,
}
pub type MYSQLND_FIELD = st_mysqlnd_field;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status {
    pub warning_count: ::core::ffi::c_uint,
    pub server_status: ::core::ffi::c_uint,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub m: *mut st_mysqlnd_upsert_status_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status_methods {
    pub reset: func_mysqlnd_upsert_status__reset,
    pub set_affected_rows_to_error: func_mysqlnd_upsert_status__set_affected_rows_to_error,
}
pub type func_mysqlnd_upsert_status__set_affected_rows_to_error =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
pub type MYSQLND_UPSERT_STATUS = st_mysqlnd_upsert_status;
pub type func_mysqlnd_upsert_status__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info {
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub error_list: zend_llist,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_error_info_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info_methods {
    pub reset: func_mysqlnd_error_info__reset,
    pub set_client_error: func_mysqlnd_error_info__set_client_error,
}
pub type func_mysqlnd_error_info__set_client_error = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ERROR_INFO,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> (),
>;
pub type MYSQLND_ERROR_INFO = st_mysqlnd_error_info;
pub type func_mysqlnd_error_info__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_ERROR_INFO) -> ()>;
pub type func_mysqlnd_local_infile__init = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut zend_uchar,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__error = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__end =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_charset {
    pub nr: ::core::ffi::c_uint,
    pub name: *const ::core::ffi::c_char,
    pub collation: *const ::core::ffi::c_char,
    pub char_minlen: ::core::ffi::c_uint,
    pub char_maxlen: ::core::ffi::c_uint,
    pub comment: *const ::core::ffi::c_char,
    pub mb_charlen: ::core::ffi::c_short,
    pub mb_valid: ::core::ffi::c_short,
    pub lowest_mb_byte: ::core::ffi::c_uint,
}
pub type MYSQLND_CHARSET = st_mysqlnd_charset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_infile {
    pub local_infile_init: func_mysqlnd_local_infile__init,
    pub local_infile_read: func_mysqlnd_local_infile__read,
    pub local_infile_error: func_mysqlnd_local_infile__error,
    pub local_infile_end: func_mysqlnd_local_infile__end,
}
pub type MYSQLND_INFILE = st_mysqlnd_infile;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_session_options {
    pub flags: ::core::ffi::c_uint,
    pub num_commands: ::core::ffi::c_uint,
    pub init_commands: *mut *mut ::core::ffi::c_char,
    pub cfg_file: *mut ::core::ffi::c_char,
    pub cfg_section: *mut ::core::ffi::c_char,
    pub auth_protocol: *mut ::core::ffi::c_char,
    pub connect_attr: *mut HashTable,
    pub unused1: *mut ::core::ffi::c_char,
    pub unused2: *mut ::core::ffi::c_char,
    pub unused3: *mut ::core::ffi::c_char,
    pub protocol: enum_mysqlnd_session_protocol_type,
    pub charset_name: *mut ::core::ffi::c_char,
    pub max_allowed_packet: ::core::ffi::c_uint,
    pub int_and_float_native: bool,
    pub local_infile_directory: *mut ::core::ffi::c_char,
}
pub type MYSQLND_SESSION_OPTIONS = st_mysqlnd_session_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_options {
    pub timeout_connect: ::core::ffi::c_uint,
    pub timeout_read: ::core::ffi::c_uint,
    pub timeout_write: ::core::ffi::c_uint,
    pub net_read_buffer_size: size_t,
    pub ssl_key: *mut ::core::ffi::c_char,
    pub ssl_cert: *mut ::core::ffi::c_char,
    pub ssl_ca: *mut ::core::ffi::c_char,
    pub ssl_capath: *mut ::core::ffi::c_char,
    pub ssl_cipher: *mut ::core::ffi::c_char,
    pub ssl_passphrase: *mut ::core::ffi::c_char,
    pub ssl_verify_peer: mysqlnd_ssl_peer,
}
pub type mysqlnd_ssl_peer = ::core::ffi::c_uint;
pub const MYSQLND_SSL_PEER_DONT_VERIFY: mysqlnd_ssl_peer = 2;
pub const MYSQLND_SSL_PEER_VERIFY: mysqlnd_ssl_peer = 1;
pub const MYSQLND_SSL_PEER_DEFAULT: mysqlnd_ssl_peer = 0;
pub type MYSQLND_VIO_OPTIONS = st_mysqlnd_vio_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection {
    pub data: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_conn_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_methods {
    pub connect: func_mysqlnd_data__connect,
    pub clone_object: func_mysqlnd_conn__clone_object,
    pub dtor: func_mysqlnd_conn__dtor,
    pub close: func_mysqlnd_conn__close,
}
pub type func_mysqlnd_conn__close =
    Option<unsafe extern "C" fn(*mut MYSQLND, enum_connection_close_type) -> enum_func_status>;
pub type MYSQLND = st_mysqlnd_connection;
pub type func_mysqlnd_conn__dtor = Option<unsafe extern "C" fn(*mut MYSQLND) -> ()>;
pub type func_mysqlnd_conn__clone_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONN_DATA = st_mysqlnd_connection_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_data {
    pub protocol_frame_codec: *mut MYSQLND_PFC,
    pub vio: *mut MYSQLND_VIO,
    pub payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    pub scheme: MYSQLND_STRING,
    pub thread_id: uint64_t,
    pub server_version: *mut ::core::ffi::c_char,
    pub host_info: *mut ::core::ffi::c_char,
    pub authentication_plugin_data: MYSQLND_STRING,
    pub charset: *const MYSQLND_CHARSET,
    pub greet_charset: *const MYSQLND_CHARSET,
    pub infile: MYSQLND_INFILE,
    pub protocol_version: ::core::ffi::c_uint,
    pub port: ::core::ffi::c_uint,
    pub server_capabilities: zend_ulong,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub last_message: MYSQLND_STRING,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub state: MYSQLND_CONNECTION_STATE,
    pub last_query_type: enum_mysqlnd_query_type,
    pub current_result: *mut MYSQLND_RES,
    pub refcount: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
    pub options: *mut MYSQLND_SESSION_OPTIONS,
    pub options_impl: MYSQLND_SESSION_OPTIONS,
    pub stats: *mut MYSQLND_STATS,
    pub client_api_capabilities: size_t,
    pub async_read_cb: zval,
    pub async_err_cb: zval,
    pub in_async_read_cb: bool,
    pub in_async_err_cb: bool,
    pub object_factory: st_mysqlnd_object_factory_methods,
    pub command: *mut st_mysqlnd_command_methods,
    pub m: *mut st_mysqlnd_conn_data_methods,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_data_methods {
    pub connect: func_mysqlnd_conn_data__connect,
    pub escape_string: func_mysqlnd_conn_data__escape_string,
    pub set_charset: func_mysqlnd_conn_data__set_charset,
    pub query: func_mysqlnd_conn_data__query,
    pub send_query: func_mysqlnd_conn_data__send_query,
    pub reap_query: func_mysqlnd_conn_data__reap_query,
    pub use_result: func_mysqlnd_conn_data__use_result,
    pub store_result: func_mysqlnd_conn_data__store_result,
    pub next_result: func_mysqlnd_conn_data__next_result,
    pub more_results: func_mysqlnd_conn_data__more_results,
    pub stmt_init: func_mysqlnd_conn_data__stmt_init,
    pub refresh_server: func_mysqlnd_conn_data__refresh_server,
    pub ping: func_mysqlnd_conn_data__ping,
    pub kill_connection: func_mysqlnd_conn_data__kill_connection,
    pub select_db: func_mysqlnd_conn_data__select_db,
    pub server_dump_debug_information: func_mysqlnd_conn_data__server_dump_debug_information,
    pub change_user: func_mysqlnd_conn_data__change_user,
    pub get_error_no: func_mysqlnd_conn_data__get_error_no,
    pub get_error_str: func_mysqlnd_conn_data__get_error_str,
    pub get_sqlstate: func_mysqlnd_conn_data__get_sqlstate,
    pub get_thread_id: func_mysqlnd_conn_data__get_thread_id,
    pub get_statistics: func_mysqlnd_conn_data__get_statistics,
    pub get_server_version: func_mysqlnd_conn_data__get_server_version,
    pub get_server_information: func_mysqlnd_conn_data__get_server_information,
    pub get_server_statistics: func_mysqlnd_conn_data__get_server_statistics,
    pub get_host_information: func_mysqlnd_conn_data__get_host_information,
    pub get_protocol_information: func_mysqlnd_conn_data__get_protocol_information,
    pub get_last_message: func_mysqlnd_conn_data__get_last_message,
    pub charset_name: func_mysqlnd_conn_data__charset_name,
    pub list_method: func_mysqlnd_conn_data__list_method,
    pub get_last_insert_id: func_mysqlnd_conn_data__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_conn_data__get_affected_rows,
    pub get_warning_count: func_mysqlnd_conn_data__get_warning_count,
    pub get_field_count: func_mysqlnd_conn_data__get_field_count,
    pub get_server_status: func_mysqlnd_conn_data__get_server_status,
    pub set_server_option: func_mysqlnd_conn_data__set_server_option,
    pub set_client_option: func_mysqlnd_conn_data__set_client_option,
    pub free_contents: func_mysqlnd_conn_data__free_contents,
    pub free_options: func_mysqlnd_conn_data__free_options,
    pub dtor: func_mysqlnd_conn_data__dtor,
    pub query_read_result_set_header: func_mysqlnd_conn_data__query_read_result_set_header,
    pub get_reference: func_mysqlnd_conn_data__get_reference,
    pub free_reference: func_mysqlnd_conn_data__free_reference,
    pub restart_psession: func_mysqlnd_conn_data__restart_psession,
    pub end_psession: func_mysqlnd_conn_data__end_psession,
    pub send_close: func_mysqlnd_conn_data__send_close,
    pub ssl_set: func_mysqlnd_conn_data__ssl_set,
    pub result_init: func_mysqlnd_conn_data__result_init,
    pub set_autocommit: func_mysqlnd_conn_data__set_autocommit,
    pub tx_commit: func_mysqlnd_conn_data__tx_commit,
    pub tx_rollback: func_mysqlnd_conn_data__tx_rollback,
    pub tx_begin: func_mysqlnd_conn_data__tx_begin,
    pub tx_commit_or_rollback: func_mysqlnd_conn_data__tx_commit_or_rollback,
    pub tx_cor_options_to_string: func_mysqlnd_conn_data__tx_cor_options_to_string,
    pub tx_savepoint: func_mysqlnd_conn_data__tx_savepoint,
    pub tx_savepoint_release: func_mysqlnd_conn_data__tx_savepoint_release,
    pub execute_init_commands: func_mysqlnd_conn_data__execute_init_commands,
    pub get_updated_connect_flags: func_mysqlnd_conn_data__get_updated_connect_flags,
    pub connect_handshake: func_mysqlnd_conn_data__connect_handshake,
    pub fetch_auth_plugin_by_name: func_mysqlnd_conn_data__fetch_auth_plugin_by_name,
    pub set_client_option_2d: func_mysqlnd_conn_data__set_client_option_2d,
    pub negotiate_client_api_capabilities:
        func_mysqlnd_conn_data__negotiate_client_api_capabilities,
    pub get_client_api_capabilities: func_mysqlnd_conn_data__get_client_api_capabilities,
    pub get_scheme: func_mysqlnd_conn_data__get_scheme,
}
pub type func_mysqlnd_conn_data__get_scheme = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        *mut MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        *mut bool,
        *mut bool,
    ) -> MYSQLND_STRING,
>;
pub type func_mysqlnd_conn_data__get_client_api_capabilities =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> size_t>;
pub type func_mysqlnd_conn_data__negotiate_client_api_capabilities =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, size_t) -> size_t>;
pub type func_mysqlnd_conn_data__set_client_option_2d = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__fetch_auth_plugin_by_name = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut st_mysqlnd_authentication_plugin,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_authentication_plugin {
    pub plugin_header: st_mysqlnd_plugin_header,
    pub methods: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub get_auth_data: func_auth_plugin__get_auth_data,
    pub handle_server_response: func_auth_plugin__handle_server_response,
}
pub type func_auth_plugin__handle_server_response = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut MYSQLND_CONN_DATA,
        *const zend_uchar,
        size_t,
        *const ::core::ffi::c_char,
        size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
        *mut *mut zend_uchar,
        *mut size_t,
    ) -> enum_func_status,
>;
pub type func_auth_plugin__get_auth_data = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut size_t,
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
        *mut zend_uchar,
        size_t,
        *const MYSQLND_SESSION_OPTIONS,
        *const MYSQLND_PFC_DATA,
        zend_ulong,
    ) -> *mut zend_uchar,
>;
pub type MYSQLND_PFC_DATA = st_mysqlnd_protocol_frame_codec_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec_data {
    pub stream: *mut php_stream,
    pub compressed: bool,
    pub ssl: bool,
    pub flags: uint64_t,
    pub sha256_server_public_key: *mut ::core::ffi::c_char,
    pub uncompressed_data: *mut MYSQLND_READ_BUFFER,
    pub packet_no: zend_uchar,
    pub compressed_envelope_packet_no: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_packet_frame_codec_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_packet_frame_codec_methods {
    pub init: func_mysqlnd_pfc__init,
    pub dtor: func_mysqlnd_pfc__dtor,
    pub reset: func_mysqlnd_pfc__reset,
    pub set_client_option: func_mysqlnd_pfc__set_client_option,
    pub decode: func_mysqlnd_pfc__decode,
    pub encode: func_mysqlnd_pfc__encode,
    pub send: func_mysqlnd_pfc__send,
    pub receive: func_mysqlnd_pfc__receive,
    pub read_compressed_packet_from_stream_and_fill_read_buffer:
        func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer,
    pub free_contents: func_mysqlnd_pfc__free_contents,
}
pub type func_mysqlnd_pfc__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_PFC) -> ()>;
pub type MYSQLND_PFC = st_mysqlnd_protocol_frame_codec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec {
    pub cmd_buffer: MYSQLND_CMD_BUFFER,
    pub data: *mut st_mysqlnd_protocol_frame_codec_data,
    pub persistent: bool,
}
pub type func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
pub type MYSQLND_VIO = st_mysqlnd_vio;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio {
    pub data: *mut st_mysqlnd_vio_data,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_data {
    pub stream: *mut php_stream,
    pub ssl: bool,
    pub options: MYSQLND_VIO_OPTIONS,
    pub unused_pad1: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_vio_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_methods {
    pub init: func_mysqlnd_vio__init,
    pub dtor: func_mysqlnd_vio__dtor,
    pub connect: func_mysqlnd_vio__connect,
    pub close_stream: func_mysqlnd_vio__close_stream,
    pub open_pipe: func_mysqlnd_vio__open_stream,
    pub open_tcp_or_unix: func_mysqlnd_vio__open_stream,
    pub get_stream: func_mysqlnd_vio__get_stream,
    pub set_stream: func_mysqlnd_vio__set_stream,
    pub has_valid_stream: func_mysqlnd_vio__has_valid_stream,
    pub get_open_stream: func_mysqlnd_vio__get_open_stream,
    pub set_client_option: func_mysqlnd_vio__set_client_option,
    pub post_connect_set_opt: func_mysqlnd_vio__post_connect_set_opt,
    pub enable_ssl: func_mysqlnd_vio__enable_ssl,
    pub disable_ssl: func_mysqlnd_vio__disable_ssl,
    pub network_read: func_mysqlnd_vio__network_read,
    pub network_write: func_mysqlnd_vio__network_write,
    pub consume_uneaten_data: func_mysqlnd_vio__consume_uneaten_data,
    pub free_contents: func_mysqlnd_vio__free_contents,
}
pub type func_mysqlnd_vio__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> ()>;
pub type func_mysqlnd_vio__consume_uneaten_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, php_mysqlnd_server_command) -> size_t>;
pub type func_mysqlnd_vio__network_write = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *const zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> ssize_t,
>;
pub type func_mysqlnd_vio__network_read = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__disable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__enable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__post_connect_set_opt = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> (),
>;
pub type func_mysqlnd_vio__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__get_open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_ERROR_INFO,
    ) -> func_mysqlnd_vio__open_stream,
>;
pub type func_mysqlnd_vio__open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> *mut php_stream,
>;
pub type func_mysqlnd_vio__has_valid_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> bool>;
pub type func_mysqlnd_vio__set_stream =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, *mut php_stream) -> enum_func_status>;
pub type func_mysqlnd_vio__get_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> *mut php_stream>;
pub type func_mysqlnd_vio__close_stream = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__receive = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__send = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> size_t,
>;
pub type func_mysqlnd_pfc__encode = Option<
    unsafe extern "C" fn(
        *mut zend_uchar,
        *mut size_t,
        *const zend_uchar,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__decode = Option<
    unsafe extern "C" fn(*mut zend_uchar, size_t, *const zend_uchar, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__reset = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type MYSQLND_READ_BUFFER = st_mysqlnd_read_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_read_buffer {
    pub data: *mut zend_uchar,
    pub offset: size_t,
    pub size: size_t,
    pub len: size_t,
    pub is_empty: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> bool>,
    pub read:
        Option<unsafe extern "C" fn(*mut st_mysqlnd_read_buffer, size_t, *mut zend_uchar) -> ()>,
    pub bytes_left: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> size_t>,
    pub free_buffer: Option<unsafe extern "C" fn(*mut *mut st_mysqlnd_read_buffer) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_header {
    pub plugin_api_version: ::core::ffi::c_uint,
    pub plugin_name: *const ::core::ffi::c_char,
    pub plugin_version: zend_ulong,
    pub plugin_string_version: *const ::core::ffi::c_char,
    pub plugin_license: *const ::core::ffi::c_char,
    pub plugin_author: *const ::core::ffi::c_char,
    pub plugin_stats: C2RustUnnamed_17,
    pub m: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub plugin_shutdown: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> enum_func_status>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub values: *mut MYSQLND_STATS,
    pub names: *const MYSQLND_STRING,
}
pub type func_mysqlnd_conn_data__connect_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_updated_connect_flags = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> ::core::ffi::c_uint,
>;
pub type func_mysqlnd_conn_data__execute_init_commands =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_savepoint_release = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_savepoint = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_cor_options_to_string = Option<
    unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut smart_str, ::core::ffi::c_uint) -> (),
>;
pub type func_mysqlnd_conn_data__tx_commit_or_rollback = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_begin = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_rollback =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_commit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__set_autocommit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__result_init =
    Option<unsafe extern "C" fn(::core::ffi::c_uint) -> *mut MYSQLND_RES>;
pub type MYSQLND_RES = st_mysqlnd_res;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub type_0: enum_mysqlnd_res_type,
    pub field_count: ::core::ffi::c_uint,
    pub row_data: *mut zval,
    pub free_row_data: bool,
    pub meta: *mut MYSQLND_RES_METADATA,
    pub stored_data: *mut MYSQLND_RES_BUFFERED,
    pub unbuf: *mut MYSQLND_RES_UNBUFFERED,
    pub memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub m: st_mysqlnd_res_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub use_result: func_mysqlnd_res__use_result,
    pub store_result: func_mysqlnd_res__store_result,
    pub fetch_into: func_mysqlnd_res__fetch_into,
    pub fetch_row_c: func_mysqlnd_res__fetch_row_c,
    pub num_rows: func_mysqlnd_res__num_rows,
    pub num_fields: func_mysqlnd_res__num_fields,
    pub skip_result: func_mysqlnd_res__skip_result,
    pub seek_data: func_mysqlnd_res__seek_data,
    pub seek_field: func_mysqlnd_res__seek_field,
    pub field_tell: func_mysqlnd_res__field_tell,
    pub fetch_field: func_mysqlnd_res__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res__fetch_fields,
    pub read_result_metadata: func_mysqlnd_res__read_result_metadata,
    pub fetch_lengths: func_mysqlnd_res__fetch_lengths,
    pub store_result_fetch_data: func_mysqlnd_res__store_result_fetch_data,
    pub free_result_buffers: func_mysqlnd_res__free_result_buffers,
    pub free_result: func_mysqlnd_res__free_result,
    pub free_result_contents: func_mysqlnd_res__free_result_contents,
    pub result_meta_init: func_mysqlnd_res__result_meta_init,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
    pub unused4: *mut ::core::ffi::c_void,
    pub unused5: *mut ::core::ffi::c_void,
}
pub type func_mysqlnd_res__result_meta_init = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint) -> *mut MYSQLND_RES_METADATA,
>;
pub type MYSQLND_RES_METADATA = st_mysqlnd_result_metadata;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_metadata {
    pub fields: *mut MYSQLND_FIELD,
    pub m: *mut st_mysqlnd_res_meta_methods,
    pub current_field: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_meta_methods {
    pub fetch_field: func_mysqlnd_res_meta__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res_meta__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res_meta__fetch_fields,
    pub field_tell: func_mysqlnd_res_meta__field_tell,
    pub field_seek: func_mysqlnd_res_meta__field_seek,
    pub read_metadata: func_mysqlnd_res_meta__read_metadata,
    pub clone_metadata: func_mysqlnd_res_meta__clone_metadata,
    pub free_metadata: func_mysqlnd_res_meta__free_metadata,
}
pub type func_mysqlnd_res_meta__free_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> ()>;
pub type func_mysqlnd_res_meta__clone_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *const MYSQLND_RES_METADATA,
    ) -> *mut MYSQLND_RES_METADATA,
>;
pub type func_mysqlnd_res_meta__read_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES_METADATA,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res_meta__field_seek = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET,
>;
pub type MYSQLND_FIELD_OFFSET = ::core::ffi::c_uint;
pub type func_mysqlnd_res_meta__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_METADATA) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res_meta__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res_meta__fetch_field_direct = Option<
    unsafe extern "C" fn(*const MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD,
>;
pub type func_mysqlnd_res_meta__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__free_result_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, bool) -> enum_func_status>;
pub type func_mysqlnd_res__free_result_buffers =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__store_result_fetch_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
        *mut MYSQLND_RES_METADATA,
        *mut *mut MYSQLND_ROW_BUFFER,
        bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> *const size_t>;
pub type func_mysqlnd_res__read_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_res__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field_direct =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_res__skip_result = Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__num_fields =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_res__num_rows = Option<unsafe extern "C" fn(*const MYSQLND_RES) -> uint64_t>;
pub type func_mysqlnd_res__fetch_row_c =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> MYSQLND_ROW_C>;
pub type MYSQLND_ROW_C = *mut *mut ::core::ffi::c_char;
pub type func_mysqlnd_res__fetch_into =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint, *mut zval) -> ()>;
pub type func_mysqlnd_res__store_result = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_STMT_DATA,
    ) -> *mut MYSQLND_RES,
>;
pub type MYSQLND_STMT_DATA = st_mysqlnd_stmt_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_data {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub stmt_id: zend_ulong,
    pub flags: zend_ulong,
    pub state: enum_mysqlnd_stmt_state,
    pub result: *mut MYSQLND_RES,
    pub field_count: ::core::ffi::c_uint,
    pub param_count: ::core::ffi::c_uint,
    pub send_types_to_server: ::core::ffi::c_uchar,
    pub param_bind: *mut MYSQLND_PARAM_BIND,
    pub result_bind: *mut MYSQLND_RESULT_BIND,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub update_max_length: bool,
    pub cursor_exists: bool,
    pub default_rset_handler: mysqlnd_stmt_use_or_store_func,
    pub execute_read_cb: zval,
    pub execute_err_cb: zval,
    pub in_execute_read_cb: bool,
    pub in_execute_err_cb: bool,
    pub execute_cmd_buffer: MYSQLND_CMD_BUFFER,
    pub execute_count: ::core::ffi::c_uint,
}
pub type mysqlnd_stmt_use_or_store_func =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type MYSQLND_STMT = st_mysqlnd_stmt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt {
    pub data: *mut MYSQLND_STMT_DATA,
    pub m: *mut st_mysqlnd_stmt_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_methods {
    pub prepare: func_mysqlnd_stmt__prepare,
    pub send_execute: func_mysqlnd_stmt__send_execute,
    pub execute: func_mysqlnd_stmt__execute,
    pub use_result: func_mysqlnd_stmt__use_result,
    pub store_result: func_mysqlnd_stmt__store_result,
    pub get_result: func_mysqlnd_stmt__get_result,
    pub more_results: func_mysqlnd_stmt__more_results,
    pub next_result: func_mysqlnd_stmt__next_result,
    pub free_result: func_mysqlnd_stmt__free_result,
    pub seek_data: func_mysqlnd_stmt__seek_data,
    pub reset: func_mysqlnd_stmt__reset,
    pub close_on_server: func_mysqlnd_stmt__close_on_server,
    pub dtor: func_mysqlnd_stmt__dtor,
    pub fetch: func_mysqlnd_stmt__fetch,
    pub bind_parameters: func_mysqlnd_stmt__bind_parameters,
    pub bind_one_parameter: func_mysqlnd_stmt__bind_one_parameter,
    pub refresh_bind_param: func_mysqlnd_stmt__refresh_bind_param,
    pub bind_result: func_mysqlnd_stmt__bind_result,
    pub bind_one_result: func_mysqlnd_stmt__bind_one_result,
    pub send_long_data: func_mysqlnd_stmt__send_long_data,
    pub get_result_metadata: func_mysqlnd_stmt__get_result_metadata,
    pub get_last_insert_id: func_mysqlnd_stmt__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_stmt__get_affected_rows,
    pub get_num_rows: func_mysqlnd_stmt__get_num_rows,
    pub get_param_count: func_mysqlnd_stmt__get_param_count,
    pub get_field_count: func_mysqlnd_stmt__get_field_count,
    pub get_warning_count: func_mysqlnd_stmt__get_warning_count,
    pub get_error_no: func_mysqlnd_stmt__get_error_no,
    pub get_error_str: func_mysqlnd_stmt__get_error_str,
    pub get_sqlstate: func_mysqlnd_stmt__get_sqlstate,
    pub get_attribute: func_mysqlnd_stmt__get_attribute,
    pub set_attribute: func_mysqlnd_stmt__set_attribute,
    pub alloc_parameter_bind: func_mysqlnd_stmt__alloc_param_bind,
    pub alloc_result_bind: func_mysqlnd_stmt__alloc_result_bind,
    pub free_parameter_bind: func_mysqlnd_stmt__free_parameter_bind,
    pub free_result_bind: func_mysqlnd_stmt__free_result_bind,
    pub get_server_status: func_mysqlnd_stmt__server_status,
    pub generate_execute_request: func_mysqlnd_stmt__generate_execute_request,
    pub parse_execute_response: func_mysqlnd_stmt__parse_execute_response,
    pub free_stmt_content: func_mysqlnd_stmt__free_stmt_content,
    pub flush: func_mysqlnd_stmt__flush,
    pub free_stmt_result: func_mysqlnd_stmt__free_stmt_result,
}
pub type func_mysqlnd_stmt__free_stmt_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__flush =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_stmt_content =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__parse_execute_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_parse_exec_response_type,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__generate_execute_request = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        *mut *mut zend_uchar,
        *mut size_t,
        *mut bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__free_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> ()>;
pub type MYSQLND_RESULT_BIND = st_mysqlnd_result_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_bind {
    pub zv: zval,
    pub bound: bool,
}
pub type func_mysqlnd_stmt__free_parameter_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> ()>;
pub type MYSQLND_PARAM_BIND = st_mysqlnd_param_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_param_bind {
    pub zv: zval,
    pub type_0: zend_uchar,
    pub flags: enum_param_bind_flags,
}
pub type func_mysqlnd_stmt__alloc_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RESULT_BIND>;
pub type func_mysqlnd_stmt__alloc_param_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_PARAM_BIND>;
pub type func_mysqlnd_stmt__set_attribute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *const ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_attribute = Option<
    unsafe extern "C" fn(
        *const MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_param_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__send_long_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        zend_ulong,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_one_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__refresh_bind_param =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_one_parameter = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *mut zval,
        zend_uchar,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_parameters =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__dtor =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__close_on_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__seek_data =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> bool>;
pub type func_mysqlnd_stmt__get_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__send_execute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_send_execute_type,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__prepare = Option<
    unsafe extern "C" fn(*mut MYSQLND_STMT, *const ::core::ffi::c_char, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_res__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_STMT_DATA) -> *mut MYSQLND_RES>;
pub type mysqlnd_fetch_row_func = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut *mut zval,
        ::core::ffi::c_uint,
        *mut bool,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_UNBUFFERED = st_mysqlnd_unbuffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_unbuffered_result {
    pub m: st_mysqlnd_result_unbuffered_methods,
    pub row_count: uint64_t,
    pub last_row_buffer: MYSQLND_ROW_BUFFER,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub row_packet: *mut st_mysqlnd_packet_row,
    pub field_count: ::core::ffi::c_uint,
    pub eof_reached: bool,
    pub stmt: *mut MYSQLND_STMT_DATA,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_row {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint32_t,
    pub eof: bool,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub row_buffer: MYSQLND_ROW_BUFFER,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub binary_protocol: bool,
    pub fields_metadata: *mut MYSQLND_FIELD,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type MYSQLND_PACKET_HEADER = st_mysqlnd_packet_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_header {
    pub size: size_t,
    pub packet_no: zend_uchar,
    pub m: *mut mysqlnd_packet_methods,
}
pub type mysqlnd_packet_methods = st_mysqlnd_packet_methods;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_methods {
    pub read_from_net: Option<
        unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut ::core::ffi::c_void) -> enum_func_status,
    >,
    pub write_to_net:
        Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut ::core::ffi::c_void) -> size_t>,
    pub free_mem: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_unbuffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_unbuffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_unbuffered__fetch_lengths,
    pub free_result: func_mysqlnd_result_unbuffered__free_result,
}
pub type func_mysqlnd_result_unbuffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_UNBUFFERED, *mut MYSQLND_STATS) -> ()>;
pub type func_mysqlnd_result_unbuffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_unbuffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> uint64_t>;
pub type func_mysqlnd_res__row_decoder = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ROW_BUFFER,
        *mut zval,
        ::core::ffi::c_uint,
        *const MYSQLND_FIELD,
        bool,
        *mut MYSQLND_STATS,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_BUFFERED = st_mysqlnd_buffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_buffered_result {
    pub m: st_mysqlnd_result_buffered_methods,
    pub row_buffers: *mut MYSQLND_ROW_BUFFER,
    pub row_count: uint64_t,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub references: ::core::ffi::c_uint,
    pub error_info: MYSQLND_ERROR_INFO,
    pub field_count: ::core::ffi::c_uint,
    pub stmt: *mut MYSQLND_STMT_DATA,
    pub current_row: uint64_t,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_buffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_buffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_buffered__fetch_lengths,
    pub data_seek: func_mysqlnd_result_buffered__data_seek,
    pub free_result: func_mysqlnd_result_buffered__free_result,
}
pub type func_mysqlnd_result_buffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED) -> ()>;
pub type func_mysqlnd_result_buffered__data_seek =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_result_buffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_buffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> uint64_t>;
pub type func_mysqlnd_conn_data__ssl_set = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__send_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__end_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__restart_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_CONN_DATA>;
pub type func_mysqlnd_conn_data__query_read_result_set_header =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_conn_data__dtor = Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_options =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_server_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__list_method = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> *mut MYSQLND_RES,
>;
pub type func_mysqlnd_conn_data__charset_name =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_last_message =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_protocol_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_host_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_server_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_version =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> zend_ulong>;
pub type func_mysqlnd_conn_data__get_statistics =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut zval) -> ()>;
pub type func_mysqlnd_conn_data__get_thread_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__change_user = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        bool,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__server_dump_debug_information =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__select_db = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__kill_connection =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__refresh_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_conn_data__stmt_init =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_conn_data__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> bool>;
pub type func_mysqlnd_conn_data__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__reap_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__send_query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_charset = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__escape_string = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
    ) -> zend_ulong,
>;
pub type func_mysqlnd_conn_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_command_methods {
    pub set_option: func_mysqlnd_execute_com_set_option,
    pub debug: func_mysqlnd_execute_com_debug,
    pub init_db: func_mysqlnd_execute_com_init_db,
    pub ping: func_mysqlnd_execute_com_ping,
    pub statistics: func_mysqlnd_execute_com_statistics,
    pub process_kill: func_mysqlnd_execute_com_process_kill,
    pub refresh: func_mysqlnd_execute_com_refresh,
    pub quit: func_mysqlnd_execute_com_quit,
    pub query: func_mysqlnd_execute_com_query,
    pub change_user: func_mysqlnd_execute_com_change_user,
    pub reap_result: func_mysqlnd_execute_com_reap_result,
    pub stmt_prepare: func_mysqlnd_execute_com_stmt_prepare,
    pub stmt_execute: func_mysqlnd_execute_com_stmt_execute,
    pub stmt_fetch: func_mysqlnd_execute_com_stmt_fetch,
    pub stmt_reset: func_mysqlnd_execute_com_stmt_reset,
    pub stmt_send_long_data: func_mysqlnd_execute_com_stmt_send_long_data,
    pub stmt_close: func_mysqlnd_execute_com_stmt_close,
    pub enable_ssl: func_mysqlnd_execute_com_enable_ssl,
    pub handshake: func_mysqlnd_execute_com_handshake,
}
pub type func_mysqlnd_execute_com_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_enable_ssl = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        size_t,
        size_t,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_stmt_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_send_long_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_prepare =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_reap_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_change_user =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING, bool) -> enum_func_status>;
pub type func_mysqlnd_execute_com_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_quit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_refresh =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_execute_com_process_kill = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint, bool) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_execute_com_ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_init_db =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_debug =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_set_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_object_factory_methods {
    pub get_connection: func_mysqlnd_object_factory__get_connection,
    pub clone_connection_object: func_mysqlnd_object_factory__clone_connection_object,
    pub get_prepared_statement: func_mysqlnd_object_factory__get_prepared_statement,
    pub get_protocol_frame_codec: func_mysqlnd_object_factory__get_pfc,
    pub get_vio: func_mysqlnd_object_factory__get_vio,
    pub get_protocol_payload_decoder_factory:
        func_mysqlnd_object_factory__get_protocol_payload_decoder_factory,
}
pub type func_mysqlnd_object_factory__get_protocol_payload_decoder_factory = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
    ) -> *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
>;
pub type MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY = st_mysqlnd_protocol_payload_decoder_factory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_payload_decoder_factory_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory_methods {
    pub init_greet_packet: func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet,
    pub init_auth_packet: func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet,
    pub init_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet,
    pub init_change_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet,
    pub init_ok_packet: func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet,
    pub init_command_packet: func_mysqlnd_protocol_payload_decoder_factory__init_command_packet,
    pub init_eof_packet: func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet,
    pub init_rset_header_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet,
    pub init_result_field_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet,
    pub init_row_packet: func_mysqlnd_protocol_payload_decoder_factory__init_row_packet,
    pub init_stats_packet: func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet,
    pub init_prepare_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet,
    pub init_change_user_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet,
    pub init_sha256_pk_request_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet,
    pub init_sha256_pk_request_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet,
    pub init_cached_sha2_result_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet,
    pub send_command: func_mysqlnd_protocol_payload_decoder_factory__send_command,
    pub send_command_handle_response:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response,
    pub send_command_handle_OK:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK,
    pub send_command_handle_EOF:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        bool,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        mysqlnd_packet_type,
        bool,
        php_mysqlnd_server_command,
        bool,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        php_mysqlnd_server_command,
        *const zend_uchar,
        size_t,
        bool,
        *mut MYSQLND_CONNECTION_STATE,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STATS,
        func_mysqlnd_conn_data__send_close,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONNECTION_STATE = st_mysqlnd_connection_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state {
    pub state: mysqlnd_connection_state,
    pub m: *mut st_mysqlnd_connection_state_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state_methods {
    pub get: func_mysqlnd_connection_state__get,
    pub set: func_mysqlnd_connection_state__set,
}
pub type func_mysqlnd_connection_state__set =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONNECTION_STATE, mysqlnd_connection_state) -> ()>;
pub type func_mysqlnd_connection_state__get =
    Option<unsafe extern "C" fn(*const MYSQLND_CONNECTION_STATE) -> mysqlnd_connection_state>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_cached_sha2_result) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_cached_sha2_result {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint8_t,
    pub result: uint8_t,
    pub request: uint8_t,
    pub password: *mut zend_uchar,
    pub password_len: size_t,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub public_key: *mut zend_uchar,
    pub public_key_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request {
    pub header: MYSQLND_PACKET_HEADER,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_chg_user_resp) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_chg_user_resp {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint32_t,
    pub server_capabilities: uint16_t,
    pub error_info: MYSQLND_ERROR_INFO,
    pub server_asked_323_auth: bool,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_prepare_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_prepare_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub error_code: ::core::ffi::c_uchar,
    pub stmt_id: zend_ulong,
    pub field_count: ::core::ffi::c_uint,
    pub param_count: ::core::ffi::c_uint,
    pub warning_count: ::core::ffi::c_uint,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_stats) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_stats {
    pub header: MYSQLND_PACKET_HEADER,
    pub message: MYSQLND_STRING,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_row_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_row) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_res_field) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_res_field {
    pub header: MYSQLND_PACKET_HEADER,
    pub memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub metadata: *mut MYSQLND_FIELD,
    pub skip_parsing: bool,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_rset_header) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_rset_header {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: zend_ulong,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub info_or_local_file: MYSQLND_STRING,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_eof) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_eof {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint8_t,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_command_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_command) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_command {
    pub header: MYSQLND_PACKET_HEADER,
    pub command: php_mysqlnd_server_command,
    pub argument: MYSQLND_CSTRING,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_ok) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_ok {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint8_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub server_status: uint16_t,
    pub warning_count: uint16_t,
    pub message: *mut ::core::ffi::c_char,
    pub message_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_change_auth_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_change_auth_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub auth_data: *const zend_uchar,
    pub auth_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_auth_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint8_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub server_status: uint16_t,
    pub warning_count: uint16_t,
    pub message: *mut ::core::ffi::c_char,
    pub message_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_auth {
    pub header: MYSQLND_PACKET_HEADER,
    pub user: *const ::core::ffi::c_char,
    pub auth_data: *const zend_uchar,
    pub auth_data_len: size_t,
    pub db: *const ::core::ffi::c_char,
    pub auth_plugin_name: *const ::core::ffi::c_char,
    pub client_flags: uint32_t,
    pub max_packet_size: uint32_t,
    pub charset_no: uint8_t,
    pub send_auth_data: bool,
    pub is_change_user_packet: bool,
    pub silent: bool,
    pub connect_attr: *mut HashTable,
    pub db_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_greet) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_greet {
    pub header: MYSQLND_PACKET_HEADER,
    pub protocol_version: uint8_t,
    pub server_version: *mut ::core::ffi::c_char,
    pub thread_id: uint32_t,
    pub intern_auth_plugin_data: [::core::ffi::c_char; 20],
    pub authentication_plugin_data: MYSQLND_STRING,
    pub server_capabilities: uint32_t,
    pub charset_no: uint8_t,
    pub server_status: uint16_t,
    pub pre41: bool,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub auth_protocol: *mut ::core::ffi::c_char,
}
pub type func_mysqlnd_object_factory__get_vio = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_VIO,
>;
pub type func_mysqlnd_object_factory__get_pfc = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_PFC,
>;
pub type func_mysqlnd_object_factory__get_prepared_statement =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_object_factory__clone_connection_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_object_factory__get_connection =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_object_factory_methods, bool) -> *mut MYSQLND>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_debug {
    pub stream: *mut php_stream,
    pub flags: ::core::ffi::c_uint,
    pub nest_level_limit: ::core::ffi::c_uint,
    pub pid: ::core::ffi::c_int,
    pub file_name: *mut ::core::ffi::c_char,
    pub call_stack: zend_stack,
    pub call_time_stack: zend_stack,
    pub not_filtered_functions: HashTable,
    pub function_profiles: HashTable,
    pub m: *mut st_mysqlnd_debug_methods,
    pub skip_functions: *mut *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_debug_methods {
    pub open: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG, bool) -> enum_func_status>,
    pub set_mode:
        Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG, *const ::core::ffi::c_char) -> ()>,
    pub log: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> enum_func_status,
    >,
    pub log_va: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ...
        ) -> enum_func_status,
    >,
    pub func_enter: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> bool,
    >,
    pub func_leave: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            uint64_t,
        ) -> enum_func_status,
    >,
    pub close: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status>,
    pub free_handle: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status>,
}
pub type MYSQLND_DEBUG = st_mysqlnd_debug;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mysqlnd_globals {
    pub debug: *mut ::core::ffi::c_char,
    pub trace_alloc_settings: *mut ::core::ffi::c_char,
    pub dbg: *mut MYSQLND_DEBUG,
    pub trace_alloc: *mut MYSQLND_DEBUG,
    pub net_cmd_buffer_size: zend_long,
    pub net_read_buffer_size: zend_long,
    pub log_mask: zend_long,
    pub net_read_timeout: zend_long,
    pub mempool_default_size: zend_long,
    pub sha256_server_public_key: *mut ::core::ffi::c_char,
    pub collect_statistics: bool,
    pub collect_memory_statistics: bool,
}
pub type zend_mysqlnd_globals = _zend_mysqlnd_globals;
pub type ps_field_fetch_func = Option<
    unsafe extern "C" fn(
        *mut zval,
        *const MYSQLND_FIELD,
        ::core::ffi::c_uint,
        *mut *const zend_uchar,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_perm_bind {
    pub func: ps_field_fetch_func,
    pub pack_len: ::core::ffi::c_int,
    pub php_type: ::core::ffi::c_uint,
}
pub type MYSQLND_PACKET_EOF = st_mysqlnd_packet_eof;
pub type MYSQLND_PACKET_OK = st_mysqlnd_packet_ok;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_allocator_methods {
    pub m_emalloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub m_pemalloc: Option<unsafe extern "C" fn(size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_ecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t) -> *mut ::core::ffi::c_void>,
    pub m_pecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_erealloc:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *mut ::core::ffi::c_void>,
    pub m_perealloc: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, bool) -> *mut ::core::ffi::c_void,
    >,
    pub m_efree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub m_pefree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> ()>,
    pub m_pememdup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrndup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrdup:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, bool) -> *mut ::core::ffi::c_char>,
}
pub type MYSQLND_PACKET_COMMAND = st_mysqlnd_packet_command;
pub type MYSQLND_PACKET_CACHED_SHA2_RESULT = st_mysqlnd_packet_cached_sha2_result;
pub type MYSQLND_PACKET_SHA256_PK_REQUEST_RESPONSE = st_mysqlnd_packet_sha256_pk_request_response;
pub type MYSQLND_PACKET_CHG_USER_RESPONSE = st_mysqlnd_packet_chg_user_resp;
pub type MYSQLND_PACKET_PREPARE_RESPONSE = st_mysqlnd_packet_prepare_response;
pub type MYSQLND_PACKET_STATS = st_mysqlnd_packet_stats;
pub type MYSQLND_PACKET_ROW = st_mysqlnd_packet_row;
pub type MYSQLND_PACKET_RES_FIELD = st_mysqlnd_packet_res_field;
pub type MYSQLND_PACKET_RSET_HEADER = st_mysqlnd_packet_rset_header;
pub type MYSQLND_OPTIONAL_UINT64_T = st_mysqlnd_optional_uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_optional_uint64_t {
    pub value: uint64_t,
    pub has_value: bool,
}
pub type MYSQLND_PACKET_CHANGE_AUTH_RESPONSE = st_mysqlnd_packet_change_auth_response;
pub type MYSQLND_PACKET_AUTH_RESPONSE = st_mysqlnd_packet_auth_response;
pub type MYSQLND_PACKET_AUTH = st_mysqlnd_packet_auth;
pub type MYSQLND_PACKET_GREET = st_mysqlnd_packet_greet;
#[inline]
unsafe extern "C" fn atoll(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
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
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MYSQLND_MAX_PACKET_SIZE: ::core::ffi::c_long =
    256 as ::core::ffi::c_long * 256 as ::core::ffi::c_long * 256 as ::core::ffi::c_long
        - 1 as ::core::ffi::c_long;
pub const MYSQLND_SQLSTATE_LENGTH: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SERVER_MORE_RESULTS_EXISTS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SCRAMBLE_LENGTH: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const SCRAMBLE_LENGTH_323: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const CLIENT_SECURE_CONNECTION: ::core::ffi::c_int = 32768 as ::core::ffi::c_int;
pub const CLIENT_PLUGIN_AUTH: ::core::ffi::c_ulong =
    (1 as ::core::ffi::c_ulong) << 19 as ::core::ffi::c_int;
pub const CR_UNKNOWN_ERROR: ::core::ffi::c_int = 2000 as ::core::ffi::c_int;
pub const CR_SERVER_GONE_ERROR: ::core::ffi::c_int = 2006 as ::core::ffi::c_int;
pub const CR_MALFORMED_PACKET: ::core::ffi::c_int = 2027 as ::core::ffi::c_int;
pub const UNKNOWN_SQLSTATE: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"HY000\0") };
pub const UNSIGNED_FLAG: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ZEROFILL_FLAG: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const NUM_FLAG: ::core::ffi::c_int = 32768 as ::core::ffi::c_int;
pub const MYSQLND_HEADER_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MYSQLND_NULL_LENGTH: zend_ulong = !(0 as ::core::ffi::c_int) as zend_ulong;
pub const MYSQLND_INVALID_NET_FIELD_LENGTH: zend_ulong = -(2 as ::core::ffi::c_int) as zend_ulong;
#[inline]
unsafe extern "C" fn DBG_INF(msg: *const ::core::ffi::c_char) {}
#[inline]
unsafe extern "C" fn DBG_ERR(msg: *const ::core::ffi::c_char) {}
#[inline]
unsafe extern "C" fn DBG_INF_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn DBG_ERR_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
static mut unknown_sqlstate: *const ::core::ffi::c_char =
    b"HY000\0" as *const u8 as *const ::core::ffi::c_char;
#[no_mangle]
pub static mut mysqlnd_empty_string: *const ::core::ffi::c_char =
    b"\0" as *const u8 as *const ::core::ffi::c_char;
#[no_mangle]
pub static mut mysqlnd_read_header_name: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"mysqlnd_read_header\0")
};
#[no_mangle]
pub static mut mysqlnd_read_body_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"mysqlnd_read_body\0")
};
pub const ERROR_MARKER: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const EODATA_MARKER: ::core::ffi::c_int = 0xfe as ::core::ffi::c_int;
pub const MARIADB_RPL_VERSION_HACK: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"5.5.5-\0") };
#[no_mangle]
pub static mut mysqlnd_command_to_text: [*const ::core::ffi::c_char; 33] = [
    b"SLEEP\0" as *const u8 as *const ::core::ffi::c_char,
    b"QUIT\0" as *const u8 as *const ::core::ffi::c_char,
    b"INIT_DB\0" as *const u8 as *const ::core::ffi::c_char,
    b"QUERY\0" as *const u8 as *const ::core::ffi::c_char,
    b"FIELD_LIST\0" as *const u8 as *const ::core::ffi::c_char,
    b"CREATE_DB\0" as *const u8 as *const ::core::ffi::c_char,
    b"DROP_DB\0" as *const u8 as *const ::core::ffi::c_char,
    b"REFRESH\0" as *const u8 as *const ::core::ffi::c_char,
    b"SHUTDOWN\0" as *const u8 as *const ::core::ffi::c_char,
    b"STATISTICS\0" as *const u8 as *const ::core::ffi::c_char,
    b"PROCESS_INFO\0" as *const u8 as *const ::core::ffi::c_char,
    b"CONNECT\0" as *const u8 as *const ::core::ffi::c_char,
    b"PROCESS_KILL\0" as *const u8 as *const ::core::ffi::c_char,
    b"DEBUG\0" as *const u8 as *const ::core::ffi::c_char,
    b"PING\0" as *const u8 as *const ::core::ffi::c_char,
    b"TIME\0" as *const u8 as *const ::core::ffi::c_char,
    b"DELAYED_INSERT\0" as *const u8 as *const ::core::ffi::c_char,
    b"CHANGE_USER\0" as *const u8 as *const ::core::ffi::c_char,
    b"BINLOG_DUMP\0" as *const u8 as *const ::core::ffi::c_char,
    b"TABLE_DUMP\0" as *const u8 as *const ::core::ffi::c_char,
    b"CONNECT_OUT\0" as *const u8 as *const ::core::ffi::c_char,
    b"REGISTER_SLAVE\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_PREPARE\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_EXECUTE\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_SEND_LONG_DATA\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_CLOSE\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_RESET\0" as *const u8 as *const ::core::ffi::c_char,
    b"SET_OPTION\0" as *const u8 as *const ::core::ffi::c_char,
    b"STMT_FETCH\0" as *const u8 as *const ::core::ffi::c_char,
    b"DAEMON\0" as *const u8 as *const ::core::ffi::c_char,
    b"BINLOG_DUMP_GTID\0" as *const u8 as *const ::core::ffi::c_char,
    b"RESET_CONNECTION\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut packet_type_to_statistic_byte_count: [enum_mysqlnd_collected_stats; 16] = [
    STAT_LAST,
    STAT_LAST,
    STAT_BYTES_RECEIVED_OK,
    STAT_BYTES_RECEIVED_EOF,
    STAT_LAST,
    STAT_BYTES_RECEIVED_RSET_HEADER,
    STAT_BYTES_RECEIVED_RSET_FIELD_META,
    STAT_BYTES_RECEIVED_RSET_ROW,
    STAT_BYTES_RECEIVED_PREPARE_RESPONSE,
    STAT_BYTES_RECEIVED_CHANGE_USER,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
];
static mut packet_type_to_statistic_packet_count: [enum_mysqlnd_collected_stats; 16] = [
    STAT_LAST,
    STAT_LAST,
    STAT_PACKETS_RECEIVED_OK,
    STAT_PACKETS_RECEIVED_EOF,
    STAT_LAST,
    STAT_PACKETS_RECEIVED_RSET_HEADER,
    STAT_PACKETS_RECEIVED_RSET_FIELD_META,
    STAT_PACKETS_RECEIVED_RSET_ROW,
    STAT_PACKETS_RECEIVED_PREPARE_RESPONSE,
    STAT_PACKETS_RECEIVED_CHANGE_USER,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
    STAT_BYTES_SENT,
];
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_net_field_length(
    mut packet: *mut *const zend_uchar,
    mut remaining_size: size_t,
) -> zend_ulong {
    let mut p: *const zend_uchar = *packet;
    if (php_zend_type_core::value_is_zero(remaining_size)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return MYSQLND_INVALID_NET_FIELD_LENGTH;
    }
    if (*p as ::core::ffi::c_int) < 251 as ::core::ffi::c_int {
        *packet = (*packet).offset(1);
        return *p as zend_ulong;
    }
    match *p as ::core::ffi::c_int {
        251 => {
            *packet = (*packet).offset(1);
            return MYSQLND_NULL_LENGTH;
        }
        252 => {
            if (remaining_size >= 3 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(3 as ::core::ffi::c_int as isize);
                return (*p
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize) as uint16_t
                    as ::core::ffi::c_int
                    + ((*p
                        .offset(1 as ::core::ffi::c_int as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as uint16_t as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int)) as uint16_t
                    as zend_ulong;
            }
            return MYSQLND_INVALID_NET_FIELD_LENGTH;
        }
        253 => {
            if (remaining_size >= 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(4 as ::core::ffi::c_int as isize);
                return (*p
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    ) as zend_ulong;
            }
            return MYSQLND_INVALID_NET_FIELD_LENGTH;
        }
        _ => {
            if (remaining_size >= 9 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(9 as ::core::ffi::c_int as isize);
                return (*p
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as zend_ulong;
            }
            return MYSQLND_INVALID_NET_FIELD_LENGTH;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_net_field_length_ll(
    mut packet: *mut *const zend_uchar,
    mut remaining_size: size_t,
) -> MYSQLND_OPTIONAL_UINT64_T {
    let mut p: *const zend_uchar = *packet as *mut zend_uchar;
    let mut result: MYSQLND_OPTIONAL_UINT64_T = st_mysqlnd_optional_uint64_t {
        value: 0,
        has_value: false,
    };
    result.has_value = false_0 != 0;
    result.value = 0 as uint64_t;
    if (php_zend_type_core::value_is_zero(remaining_size)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return result;
    }
    if (*p as ::core::ffi::c_int) < 251 as ::core::ffi::c_int {
        *packet = (*packet).offset(1);
        result.value = *p as uint64_t;
        result.has_value = true_0 != 0;
        return result;
    }
    match *p as ::core::ffi::c_int {
        251 => {
            *packet = (*packet).offset(1);
            result.value = MYSQLND_NULL_LENGTH as uint64_t;
            result.has_value = true_0 != 0;
            return result;
        }
        252 => {
            if (remaining_size >= 3 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(3 as ::core::ffi::c_int as isize);
                result.value = (*p
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as uint16_t as ::core::ffi::c_int
                    + ((*p
                        .offset(1 as ::core::ffi::c_int as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as uint16_t as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int)) as uint16_t
                    as uint64_t;
                result.has_value = true_0 != 0;
            }
            return result;
        }
        253 => {
            if (remaining_size >= 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(4 as ::core::ffi::c_int as isize);
                result.value =
                    (*p.offset(1 as ::core::ffi::c_int as isize)
                        .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        ) as uint64_t;
                result.has_value = true_0 != 0;
            }
            return result;
        }
        _ => {
            if (remaining_size >= 9 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                *packet = (*packet).offset(9 as ::core::ffi::c_int as isize);
                result.value =
                    ((*p.offset(1 as ::core::ffi::c_int as isize)
                        .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        ) as uint64_t)
                        .wrapping_add(
                            ((*p.offset(1 as ::core::ffi::c_int as isize)
                                .offset(4 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                .wrapping_add(
                                    (*p.offset(1 as ::core::ffi::c_int as isize)
                                        .offset(5 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*p.offset(1 as ::core::ffi::c_int as isize)
                                        .offset(6 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*p.offset(1 as ::core::ffi::c_int as isize)
                                        .offset(7 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 24 as ::core::ffi::c_int,
                                ) as uint64_t)
                                << 32 as ::core::ffi::c_int,
                        );
                result.has_value = true_0 != 0;
            }
            return result;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_net_store_length(
    mut packet: *mut zend_uchar,
    length: uint64_t,
) -> *mut zend_uchar {
    if length < 251 as ::core::ffi::c_longlong as uint64_t {
        *packet = length as zend_uchar;
        return packet.offset(1 as ::core::ffi::c_int as isize);
    }
    if length < 65536 as ::core::ffi::c_longlong as uint64_t {
        let fresh24 = packet;
        packet = packet.offset(1);
        *fresh24 = 252 as zend_uchar;
        let mut def_temp: uint32_t = length as ::core::ffi::c_uint as uint32_t;
        *packet = def_temp as zend_uchar;
        *packet.offset(1 as ::core::ffi::c_int as isize) =
            (def_temp >> 8 as ::core::ffi::c_int) as zend_uchar;
        return packet.offset(2 as ::core::ffi::c_int as isize);
    }
    if length < 16777216 as ::core::ffi::c_longlong as uint64_t {
        let fresh25 = packet;
        packet = packet.offset(1);
        *fresh25 = 253 as zend_uchar;
        *(packet as *mut ::core::ffi::c_char) = length as ::core::ffi::c_char;
        *(packet as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
            (length >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *(packet as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
            (length >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
        return packet.offset(3 as ::core::ffi::c_int as isize);
    }
    let fresh26 = packet;
    packet = packet.offset(1);
    *fresh26 = 254 as zend_uchar;
    let mut def_temp_0: uint32_t = length as uint32_t;
    let mut def_temp2: uint32_t = if ::core::mem::size_of::<uint64_t>() as usize == 4 as usize {
        0 as uint32_t
    } else {
        (length >> 32 as ::core::ffi::c_int) as uint32_t
    };
    *(packet as *mut ::core::ffi::c_char) = def_temp_0 as ::core::ffi::c_char;
    *(packet as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
        (def_temp_0 >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(packet as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
        (def_temp_0 >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(packet as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
        (def_temp_0 >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(packet.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char) =
        def_temp2 as ::core::ffi::c_char;
    *(packet.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char)
        .offset(1 as ::core::ffi::c_int as isize) =
        (def_temp2 >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(packet.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char)
        .offset(2 as ::core::ffi::c_int as isize) =
        (def_temp2 >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(packet.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char)
        .offset(3 as ::core::ffi::c_int as isize) =
        (def_temp2 >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    return packet.offset(8 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_net_store_length_size(mut length: uint64_t) -> size_t {
    if length < 251 as ::core::ffi::c_longlong as uint64_t {
        return 1 as size_t;
    }
    if length < 65536 as ::core::ffi::c_longlong as uint64_t {
        return 3 as size_t;
    }
    if length < 16777216 as ::core::ffi::c_longlong as uint64_t {
        return 4 as size_t;
    }
    return 9 as size_t;
}
unsafe extern "C" fn php_mysqlnd_read_error_from_line(
    buf: *const zend_uchar,
    buf_len: size_t,
    mut error: *mut ::core::ffi::c_char,
    error_buf_len: size_t,
    mut error_no: *mut ::core::ffi::c_uint,
    mut sqlstate: *mut ::core::ffi::c_char,
) -> enum_func_status {
    let mut current_block: u64;
    let mut p: *const zend_uchar = buf;
    let mut error_msg_len: size_t = 0 as size_t;
    DBG_ENTER(b"php_mysqlnd_read_error_from_line\0" as *const u8 as *const ::core::ffi::c_char);
    *error_no = CR_UNKNOWN_ERROR as ::core::ffi::c_uint;
    memcpy(
        sqlstate as *mut ::core::ffi::c_void,
        unknown_sqlstate as *const ::core::ffi::c_void,
        MYSQLND_SQLSTATE_LENGTH as size_t,
    );
    if buf_len > 2 as size_t {
        *error_no = (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int
            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)) as uint16_t as ::core::ffi::c_uint;
        p = p.offset(2 as ::core::ffi::c_int as isize);
        if *p as ::core::ffi::c_int == '#' as i32 {
            p = p.offset(1);
            if buf_len.wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t)
                >= MYSQLND_SQLSTATE_LENGTH as size_t
            {
                memcpy(
                    sqlstate as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    MYSQLND_SQLSTATE_LENGTH as size_t,
                );
                p = p.offset(MYSQLND_SQLSTATE_LENGTH as isize);
                current_block = 3640593987805443782;
            } else {
                current_block = 7988891083115948010;
            }
        } else {
            current_block = 3640593987805443782;
        }
        match current_block {
            7988891083115948010 => {}
            _ => {
                if buf_len.wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t)
                    > 0 as size_t
                {
                    error_msg_len = (if (buf_len
                        .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t)
                        as ::core::ffi::c_int)
                        < error_buf_len.wrapping_sub(1 as size_t) as ::core::ffi::c_int
                    {
                        buf_len.wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t)
                            as ::core::ffi::c_int
                    } else {
                        error_buf_len.wrapping_sub(1 as size_t) as ::core::ffi::c_int
                    }) as size_t;
                    memcpy(
                        error as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        error_msg_len,
                    );
                }
            }
        }
    }
    *sqlstate.offset(MYSQLND_SQLSTATE_LENGTH as isize) = '\0' as i32 as ::core::ffi::c_char;
    *error.offset(error_msg_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    return FAIL;
}
unsafe extern "C" fn mysqlnd_read_header(
    mut pfc: *mut MYSQLND_PFC,
    mut vio: *mut MYSQLND_VIO,
    mut header: *mut MYSQLND_PACKET_HEADER,
    mut conn_stats: *mut MYSQLND_STATS,
    mut error_info: *mut MYSQLND_ERROR_INFO,
) -> enum_func_status {
    let mut buffer: [zend_uchar; 4] = [0; 4];
    DBG_ENTER(&raw const mysqlnd_read_header_name as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"compressed=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*pfc).data).compressed as ::core::ffi::c_int,
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*pfc).data).m.receive.expect("non-null function pointer")(
            pfc,
            vio,
            &raw mut buffer as *mut zend_uchar,
            MYSQLND_HEADER_SIZE as size_t,
            conn_stats,
            error_info,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    (*header).size = (buffer[0 as ::core::ffi::c_int as usize] as uint32_t)
        .wrapping_add(
            (buffer[1 as ::core::ffi::c_int as usize] as uint32_t) << 8 as ::core::ffi::c_int,
        )
        .wrapping_add(
            (buffer[2 as ::core::ffi::c_int as usize] as uint32_t) << 16 as ::core::ffi::c_int,
        ) as size_t;
    (*header).packet_no = *((&raw mut buffer as *mut zend_uchar)
        .offset(3 as ::core::ffi::c_int as isize) as *mut uint8_t)
        as zend_uchar;
    DBG_INF_FMT(
        b"HEADER: prot_packet_no=%u size=%3zu\0" as *const u8 as *const ::core::ffi::c_char,
        (*header).packet_no as ::core::ffi::c_int,
        (*header).size,
    );
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
        let mut v1: uint64_t = 4 as ::core::ffi::c_int as uint64_t;
        let mut v2: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
        let mut _s1: enum_mysqlnd_collected_stats = STAT_PROTOCOL_OVERHEAD_IN;
        let mut _s2: enum_mysqlnd_collected_stats = STAT_PACKETS_RECEIVED;
        if _s1 as size_t != (*_p_s).count {
            let ref mut fresh6 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
            *fresh6 = (*fresh6).wrapping_add(v1);
        }
        if _s2 as size_t != (*_p_s).count {
            let ref mut fresh7 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
            *fresh7 = (*fresh7).wrapping_add(v2);
        }
    }
    let mut _p_s_0: *mut MYSQLND_STATS = conn_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s_0.is_null()) {
        let mut v1_0: uint64_t = 4 as ::core::ffi::c_int as uint64_t;
        let mut v2_0: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
        let mut _s1_0: enum_mysqlnd_collected_stats = STAT_PROTOCOL_OVERHEAD_IN;
        let mut _s2_0: enum_mysqlnd_collected_stats = STAT_PACKETS_RECEIVED;
        if _s1_0 as size_t != (*_p_s_0).count {
            let ref mut fresh8 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s1_0 as isize);
            *fresh8 = (*fresh8).wrapping_add(v1_0);
        }
        if _s2_0 as size_t != (*_p_s_0).count {
            let ref mut fresh9 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s2_0 as isize);
            *fresh9 = (*fresh9).wrapping_add(v2_0);
        }
    }
    if php_zend_type_core::value_is_nonzero((*(*pfc).data).compressed as ::core::ffi::c_int)
        || (*(*pfc).data).packet_no as ::core::ffi::c_int
            == (*header).packet_no as ::core::ffi::c_int
    {
        (*(*pfc).data).packet_no = (*(*pfc).data).packet_no.wrapping_add(1);
        return PASS;
    }
    if php_zend_type_core::value_is_positive((*header).size) {
        let mut buf: *mut zend_uchar =
            mysqlnd_allocator
                .m_emalloc
                .expect("non-null function pointer")((*header).size) as *mut zend_uchar;
        if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*(*pfc).data).m.receive.expect("non-null function pointer")(
                pfc,
                vio,
                buf,
                (*header).size,
                conn_stats,
                error_info,
            ) as ::core::ffi::c_uint
            && *buf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == ERROR_MARKER
        {
            php_mysqlnd_read_error_from_line(
                buf.offset(1 as ::core::ffi::c_int as isize),
                (*header).size.wrapping_sub(1 as size_t),
                &raw mut (*error_info).error as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                &raw mut (*error_info).error_no,
                &raw mut (*error_info).sqlstate as *mut ::core::ffi::c_char,
            );
            mysqlnd_allocator
                .m_efree
                .expect("non-null function pointer")(buf as *mut ::core::ffi::c_void);
            return FAIL;
        }
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(buf as *mut ::core::ffi::c_void);
    }
    DBG_ERR_FMT(
        b"Logical link: packets out of order. Expected %u received %u. Packet size=%zu\0"
            as *const u8 as *const ::core::ffi::c_char,
        (*(*pfc).data).packet_no as ::core::ffi::c_int,
        (*header).packet_no as ::core::ffi::c_int,
        (*header).size,
    );
    zend_error(
        E_WARNING,
        b"Packets out of order. Expected %u received %u. Packet size=%zu\0" as *const u8
            as *const ::core::ffi::c_char,
        (*(*pfc).data).packet_no as ::core::ffi::c_int,
        (*header).packet_no as ::core::ffi::c_int,
        (*header).size,
    );
    return FAIL;
}
unsafe extern "C" fn mysqlnd_read_packet_header_and_body(
    mut packet_header: *mut MYSQLND_PACKET_HEADER,
    mut pfc: *mut MYSQLND_PFC,
    mut vio: *mut MYSQLND_VIO,
    mut stats: *mut MYSQLND_STATS,
    mut error_info: *mut MYSQLND_ERROR_INFO,
    mut connection_state: *mut MYSQLND_CONNECTION_STATE,
    buf: *mut zend_uchar,
    buf_size: size_t,
    packet_type_as_text: *const ::core::ffi::c_char,
    mut packet_type: mysqlnd_packet_type,
) -> enum_func_status {
    DBG_ENTER(b"mysqlnd_read_packet_header_and_body\0" as *const u8 as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"buf=%p size=%zu\0" as *const u8 as *const ::core::ffi::c_char,
        buf,
        buf_size,
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_header(pfc, vio, packet_header, stats, error_info) as ::core::ffi::c_uint
    {
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
        if (*error_info).error_no == 0 as ::core::ffi::c_uint {
            if 2006 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2006 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_server_gone,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
        }
        DBG_ERR_FMT(
            b"Can't read %s's header\0" as *const u8 as *const ::core::ffi::c_char,
            packet_type_as_text,
        );
        return FAIL;
    }
    if buf_size < (*packet_header).size {
        DBG_ERR_FMT(
            b"Packet buffer %zu wasn't big enough %zu, %zu bytes will be unread\0" as *const u8
                as *const ::core::ffi::c_char,
            buf_size,
            (*packet_header).size,
            (*packet_header).size.wrapping_sub(buf_size),
        );
        if 2035 as ::core::ffi::c_int != 0 {
            (*(*error_info).m)
                .set_client_error
                .expect(
                    "non-null function pointer",
                )(
                error_info,
                2035 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Packet buffer wasn't big enough; as a workaround consider increasing value of net_cmd_buffer_size\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
        };
        return FAIL;
    }
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*pfc).data).m.receive.expect("non-null function pointer")(
            pfc,
            vio,
            buf,
            (*packet_header).size,
            stats,
            error_info,
        ) as ::core::ffi::c_uint
    {
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
        if 2006 as ::core::ffi::c_int != 0 {
            (*(*error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                error_info,
                2006 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_server_gone,
            );
        } else {
            (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
        };
        DBG_ERR_FMT(
            b"Empty '%s' packet body\0" as *const u8 as *const ::core::ffi::c_char,
            packet_type_as_text,
        );
        return FAIL;
    }
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
        let mut v1: uint64_t = (4 as size_t).wrapping_add((*packet_header).size) as uint64_t;
        let mut v2: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
        let mut _s1: enum_mysqlnd_collected_stats =
            packet_type_to_statistic_byte_count[packet_type as usize];
        let mut _s2: enum_mysqlnd_collected_stats =
            packet_type_to_statistic_packet_count[packet_type as usize];
        if _s1 as size_t != (*_p_s).count {
            let ref mut fresh2 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
            *fresh2 = (*fresh2).wrapping_add(v1);
        }
        if _s2 as size_t != (*_p_s).count {
            let ref mut fresh3 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
            *fresh3 = (*fresh3).wrapping_add(v2);
        }
    }
    let mut _p_s_0: *mut MYSQLND_STATS = stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s_0.is_null()) {
        let mut v1_0: uint64_t = (4 as size_t).wrapping_add((*packet_header).size) as uint64_t;
        let mut v2_0: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
        let mut _s1_0: enum_mysqlnd_collected_stats =
            packet_type_to_statistic_byte_count[packet_type as usize];
        let mut _s2_0: enum_mysqlnd_collected_stats =
            packet_type_to_statistic_packet_count[packet_type as usize];
        if _s1_0 as size_t != (*_p_s_0).count {
            let ref mut fresh4 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s1_0 as isize);
            *fresh4 = (*fresh4).wrapping_add(v1_0);
        }
        if _s2_0 as size_t != (*_p_s_0).count {
            let ref mut fresh5 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s2_0 as isize);
            *fresh5 = (*fresh5).wrapping_add(v2_0);
        }
    }
    return PASS;
}
unsafe extern "C" fn php_mysqlnd_greet_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut version_nul_byte: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    let mut current_block: u64;
    let mut pad_start: *const zend_uchar = ::core::ptr::null::<zend_uchar>();
    let mut packet: *mut MYSQLND_PACKET_GREET = _packet as *mut MYSQLND_PACKET_GREET;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(b"php_mysqlnd_greet_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"greeting\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_GREET_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            402 as ::core::ffi::c_int,
        );
    } else {
        (*packet).authentication_plugin_data.s =
            &raw mut (*packet).intern_auth_plugin_data as *mut ::core::ffi::c_char;
        (*packet).authentication_plugin_data.l =
            ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize as size_t;
        (*packet).protocol_version = *(p as *mut uint8_t);
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                409 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).protocol_version as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    (*packet).header.size.wrapping_sub(1 as size_t),
                    &raw mut (*packet).error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_no,
                    &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char,
                );
                if (*packet).error_no == 1040 as ::core::ffi::c_uint {
                    memcpy(
                        &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        b"08004\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        MYSQLND_SQLSTATE_LENGTH as size_t,
                    );
                }
                return PASS;
            }
            if (*packet)
                .header
                .size
                .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t)
                >= (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize)
                && strncmp(
                    p as *mut ::core::ffi::c_char,
                    MARIADB_RPL_VERSION_HACK.as_ptr(),
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0
            {
                p = p.offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
            }
            version_nul_byte = memchr(
                p as *const ::core::ffi::c_void,
                '\0' as i32,
                (*packet)
                    .header
                    .size
                    .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(version_nul_byte.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    436 as ::core::ffi::c_int,
                );
            } else {
                (*packet).server_version = _estrndup(
                    p as *mut ::core::ffi::c_char,
                    version_nul_byte.offset_from(p as *const ::core::ffi::c_char)
                        as ::core::ffi::c_long as size_t,
                );
                p = (version_nul_byte as *mut ::core::ffi::c_uchar)
                    .offset(1 as ::core::ffi::c_int as isize);
                if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(
                    (4 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 2 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 2 as ::core::ffi::c_int
                        + 13 as ::core::ffi::c_int) as size_t,
                ) > (*packet).header.size) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        441 as ::core::ffi::c_int,
                    );
                } else {
                    (*packet).thread_id = (*p.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*p.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*p.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*p.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        );
                    p = p.offset(4 as ::core::ffi::c_int as isize);
                    memcpy(
                        (*packet).authentication_plugin_data.s as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        SCRAMBLE_LENGTH_323 as size_t,
                    );
                    p = p.offset(SCRAMBLE_LENGTH_323 as isize);
                    p = p.offset(1);
                    (*packet).server_capabilities = (*p.offset(0 as ::core::ffi::c_int as isize)
                        as uint16_t
                        as ::core::ffi::c_int
                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int))
                        as uint16_t as uint32_t;
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                    DBG_INF_FMT(
                        b"4.1 server_caps=%u\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*packet).server_capabilities,
                    );
                    (*packet).charset_no = *(p as *mut uint8_t);
                    p = p.offset(1);
                    (*packet).server_status =
                        (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int
                            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int)) as uint16_t;
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                    pad_start = p;
                    p = p.offset(13 as ::core::ffi::c_int as isize);
                    if (p.offset_from(buf) as ::core::ffi::c_long as size_t) < (*packet).header.size
                    {
                        memcpy(
                            (*packet)
                                .authentication_plugin_data
                                .s
                                .offset(SCRAMBLE_LENGTH_323 as isize)
                                as *mut ::core::ffi::c_void,
                            p as *const ::core::ffi::c_void,
                            (SCRAMBLE_LENGTH - SCRAMBLE_LENGTH_323) as size_t,
                        );
                        p = p.offset((SCRAMBLE_LENGTH - SCRAMBLE_LENGTH_323) as isize);
                        p = p.offset(1);
                    } else {
                        (*packet).pre41 = php_zend_type_core::value_is_nonzero(TRUE);
                    }
                    if (p.offset_from(buf) as ::core::ffi::c_long as size_t) < (*packet).header.size
                    {
                        p = p.offset(-1);
                        DBG_INF_FMT(
                            b"additional 5.5+ caps=%u\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*pad_start.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int
                                + ((*pad_start.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int))
                                as uint16_t as uint32_t,
                        );
                        (*packet).server_capabilities |=
                            ((*pad_start.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int
                                + ((*pad_start.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int))
                                as uint16_t as uint32_t)
                                << 16 as ::core::ffi::c_int;
                        (*packet).authentication_plugin_data.l =
                            *(pad_start.offset(2 as ::core::ffi::c_int as isize) as *mut uint8_t)
                                as size_t;
                        if (*packet).authentication_plugin_data.l > SCRAMBLE_LENGTH as size_t {
                            if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                                .wrapping_add(
                                    (*packet)
                                        .authentication_plugin_data
                                        .l
                                        .wrapping_sub(20 as size_t),
                                )
                                > (*packet).header.size)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    487 as ::core::ffi::c_int,
                                );
                                current_block = 13781308534962375329;
                            } else {
                                let mut new_auth_plugin_data: *mut ::core::ffi::c_char = (if 0 != 0
                                {
                                    if (*packet).authentication_plugin_data.l <= 8 as size_t {
                                        _emalloc_8()
                                    } else if (*packet).authentication_plugin_data.l <= 16 as size_t
                                    {
                                        _emalloc_16()
                                    } else if (*packet).authentication_plugin_data.l <= 24 as size_t
                                    {
                                        _emalloc_24()
                                    } else if (*packet).authentication_plugin_data.l <= 32 as size_t
                                    {
                                        _emalloc_32()
                                    } else if (*packet).authentication_plugin_data.l <= 40 as size_t
                                    {
                                        _emalloc_40()
                                    } else if (*packet).authentication_plugin_data.l <= 48 as size_t
                                    {
                                        _emalloc_48()
                                    } else if (*packet).authentication_plugin_data.l <= 56 as size_t
                                    {
                                        _emalloc_56()
                                    } else if (*packet).authentication_plugin_data.l <= 64 as size_t
                                    {
                                        _emalloc_64()
                                    } else if (*packet).authentication_plugin_data.l <= 80 as size_t
                                    {
                                        _emalloc_80()
                                    } else if (*packet).authentication_plugin_data.l <= 96 as size_t
                                    {
                                        _emalloc_96()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 112 as size_t
                                    {
                                        _emalloc_112()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 128 as size_t
                                    {
                                        _emalloc_128()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 160 as size_t
                                    {
                                        _emalloc_160()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 192 as size_t
                                    {
                                        _emalloc_192()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 224 as size_t
                                    {
                                        _emalloc_224()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 256 as size_t
                                    {
                                        _emalloc_256()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 320 as size_t
                                    {
                                        _emalloc_320()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 384 as size_t
                                    {
                                        _emalloc_384()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 448 as size_t
                                    {
                                        _emalloc_448()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 512 as size_t
                                    {
                                        _emalloc_512()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 640 as size_t
                                    {
                                        _emalloc_640()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 768 as size_t
                                    {
                                        _emalloc_768()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 896 as size_t
                                    {
                                        _emalloc_896()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 1024 as size_t
                                    {
                                        _emalloc_1024()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 1280 as size_t
                                    {
                                        _emalloc_1280()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 1536 as size_t
                                    {
                                        _emalloc_1536()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 1792 as size_t
                                    {
                                        _emalloc_1792()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 2048 as size_t
                                    {
                                        _emalloc_2048()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 2560 as size_t
                                    {
                                        _emalloc_2560()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= 3072 as size_t
                                    {
                                        _emalloc_3072()
                                    } else if (*packet).authentication_plugin_data.l
                                        <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large((*packet).authentication_plugin_data.l)
                                    } else {
                                        _emalloc_huge((*packet).authentication_plugin_data.l)
                                    }
                                } else {
                                    _emalloc((*packet).authentication_plugin_data.l)
                                })
                                    as *mut ::core::ffi::c_char;
                                memcpy(
                                    new_auth_plugin_data as *mut ::core::ffi::c_void,
                                    (*packet).authentication_plugin_data.s
                                        as *const ::core::ffi::c_void,
                                    SCRAMBLE_LENGTH as size_t,
                                );
                                memcpy(
                                    new_auth_plugin_data.offset(SCRAMBLE_LENGTH as isize)
                                        as *mut ::core::ffi::c_void,
                                    p as *const ::core::ffi::c_void,
                                    (*packet)
                                        .authentication_plugin_data
                                        .l
                                        .wrapping_sub(SCRAMBLE_LENGTH as size_t),
                                );
                                p = p.offset(
                                    (*packet)
                                        .authentication_plugin_data
                                        .l
                                        .wrapping_sub(SCRAMBLE_LENGTH as size_t)
                                        as isize,
                                );
                                (*packet).authentication_plugin_data.s = new_auth_plugin_data;
                                current_block = 13303144130133872306;
                            }
                        } else {
                            current_block = 13303144130133872306;
                        }
                    } else {
                        current_block = 13303144130133872306;
                    }
                    match current_block {
                        13781308534962375329 => {}
                        _ => {
                            if php_zend_type_core::flags_any_set((*packet).server_capabilities as ::core::ffi::c_ulong, CLIENT_PLUGIN_AUTH)
                            {
                                if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                                    .wrapping_add(1 as size_t)
                                    > (*packet).header.size)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        504 as ::core::ffi::c_int,
                                    );
                                    current_block = 13781308534962375329;
                                } else {
                                    let mut remaining_size: size_t =
                                        (*packet).header.size.wrapping_sub(p.offset_from(buf)
                                            as ::core::ffi::c_long
                                            as size_t);
                                    if php_zend_type_core::value_is_zero(remaining_size) {
                                        (*packet).auth_protocol = _estrdup(
                                            b"\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    } else {
                                        let mut null_terminator: *const ::core::ffi::c_char = memchr(
                                            p as *const ::core::ffi::c_void,
                                            '\0' as i32,
                                            remaining_size,
                                        )
                                            as *const ::core::ffi::c_char;
                                        let mut auth_protocol_len: size_t = 0;
                                        if php_zend_type_core::ptr_is_present(null_terminator.is_null()) {
                                            auth_protocol_len = null_terminator
                                                .offset_from(p as *mut ::core::ffi::c_char)
                                                as ::core::ffi::c_long
                                                as size_t;
                                        } else {
                                            auth_protocol_len = remaining_size;
                                        }
                                        let mut auth_protocol: *mut ::core::ffi::c_char = (if 0 != 0
                                        {
                                            if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 8 as size_t
                                            {
                                                _emalloc_8()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 16 as size_t
                                            {
                                                _emalloc_16()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 24 as size_t
                                            {
                                                _emalloc_24()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 32 as size_t
                                            {
                                                _emalloc_32()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 40 as size_t
                                            {
                                                _emalloc_40()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 48 as size_t
                                            {
                                                _emalloc_48()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 56 as size_t
                                            {
                                                _emalloc_56()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 64 as size_t
                                            {
                                                _emalloc_64()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 80 as size_t
                                            {
                                                _emalloc_80()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 96 as size_t
                                            {
                                                _emalloc_96()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 112 as size_t
                                            {
                                                _emalloc_112()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 128 as size_t
                                            {
                                                _emalloc_128()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 160 as size_t
                                            {
                                                _emalloc_160()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 192 as size_t
                                            {
                                                _emalloc_192()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 224 as size_t
                                            {
                                                _emalloc_224()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 256 as size_t
                                            {
                                                _emalloc_256()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 320 as size_t
                                            {
                                                _emalloc_320()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 384 as size_t
                                            {
                                                _emalloc_384()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 448 as size_t
                                            {
                                                _emalloc_448()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 512 as size_t
                                            {
                                                _emalloc_512()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 640 as size_t
                                            {
                                                _emalloc_640()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 768 as size_t
                                            {
                                                _emalloc_768()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 896 as size_t
                                            {
                                                _emalloc_896()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 1024 as size_t
                                            {
                                                _emalloc_1024()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 1280 as size_t
                                            {
                                                _emalloc_1280()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 1536 as size_t
                                            {
                                                _emalloc_1536()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 1792 as size_t
                                            {
                                                _emalloc_1792()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 2048 as size_t
                                            {
                                                _emalloc_2048()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 2560 as size_t
                                            {
                                                _emalloc_2560()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= 3072 as size_t
                                            {
                                                _emalloc_3072()
                                            } else if auth_protocol_len.wrapping_add(1 as size_t)
                                                <= ZEND_MM_MAX_LARGE_SIZE
                                            {
                                                _emalloc_large(
                                                    auth_protocol_len.wrapping_add(1 as size_t),
                                                )
                                            } else {
                                                _emalloc_huge(
                                                    auth_protocol_len.wrapping_add(1 as size_t),
                                                )
                                            }
                                        } else {
                                            _emalloc(auth_protocol_len.wrapping_add(1 as size_t))
                                        })
                                            as *mut ::core::ffi::c_char;
                                        memcpy(
                                            auth_protocol as *mut ::core::ffi::c_void,
                                            p as *const ::core::ffi::c_void,
                                            auth_protocol_len,
                                        );
                                        *auth_protocol.offset(auth_protocol_len as isize) =
                                            '\0' as i32 as ::core::ffi::c_char;
                                        (*packet).auth_protocol = auth_protocol;
                                        p = p.offset(auth_protocol_len as isize);
                                        if php_zend_type_core::ptr_is_present(null_terminator.is_null()) {
                                            p = p.offset(1);
                                        }
                                    }
                                    current_block = 16108440464692313034;
                                }
                            } else {
                                current_block = 16108440464692313034;
                            }
                            match current_block {
                                13781308534962375329 => {}
                                _ => {
                                    DBG_INF_FMT(
                                        b"proto=%u server=%s thread_id=%u\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*packet).protocol_version as ::core::ffi::c_int,
                                        (*packet).server_version,
                                        (*packet).thread_id,
                                    );
                                    DBG_INF_FMT(
                                        b"server_capabilities=%u charset_no=%u server_status=%i auth_protocol=%s scramble_length=%zu\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*packet).server_capabilities,
                                        (*packet).charset_no as ::core::ffi::c_int,
                                        (*packet).server_status as ::core::ffi::c_int,
                                        if php_zend_type_core::ptr_is_present((*packet).auth_protocol.is_null()) {
                                            (*packet).auth_protocol as *const ::core::ffi::c_char
                                        } else {
                                            b"n/a\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                        (*packet).authentication_plugin_data.l,
                                    );
                                    return PASS;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    DBG_ERR_FMT(b"GREET packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"GREET packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_greet_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_GREET = _packet as *mut MYSQLND_PACKET_GREET;
    if php_zend_type_core::ptr_is_present((*p).server_version.is_null()) {
        _efree((*p).server_version as *mut ::core::ffi::c_void);
        (*p).server_version = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*p).authentication_plugin_data.s.is_null())
        && (*p).authentication_plugin_data.s
            != &raw mut (*p).intern_auth_plugin_data as *mut ::core::ffi::c_char
    {
        _efree((*p).authentication_plugin_data.s as *mut ::core::ffi::c_void);
        (*p).authentication_plugin_data.s = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*p).auth_protocol.is_null()) {
        _efree((*p).auth_protocol as *mut ::core::ffi::c_void);
        (*p).auth_protocol = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn php_mysqlnd_auth_write(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> size_t {
    let mut buffer: [zend_uchar; 5397] = [0; 5397];
    let mut p: *mut zend_uchar =
        (&raw mut buffer as *mut zend_uchar).offset(MYSQLND_HEADER_SIZE as isize);
    let mut len: size_t = 0;
    let mut packet: *mut MYSQLND_PACKET_AUTH = _packet as *mut MYSQLND_PACKET_AUTH;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    DBG_ENTER(b"php_mysqlnd_auth_write\0" as *const u8 as *const ::core::ffi::c_char);
    if !(*packet).is_change_user_packet {
        *(p as *mut ::core::ffi::c_char) = (*packet).client_flags as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
            ((*packet).client_flags >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
            ((*packet).client_flags >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
            ((*packet).client_flags >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
        p = p.offset(4 as ::core::ffi::c_int as isize);
        *(p as *mut ::core::ffi::c_char) = (*packet).max_packet_size as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
            ((*packet).max_packet_size >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
            ((*packet).max_packet_size >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *(p as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
            ((*packet).max_packet_size >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
        p = p.offset(4 as ::core::ffi::c_int as isize);
        *(p as *mut int8_t) = (*packet).charset_no as int8_t;
        p = p.offset(1);
        memset(
            p as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            23 as size_t,
        );
        p = p.offset(23 as ::core::ffi::c_int as isize);
    }
    if php_zend_type_core::value_is_nonzero((*packet).send_auth_data as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero((*packet).is_change_user_packet as ::core::ffi::c_int)
    {
        len = if strlen((*packet).user) < 252 as size_t {
            strlen((*packet).user)
        } else {
            252 as size_t
        };
        p = zend_mempcpy(
            p as *mut ::core::ffi::c_void,
            (*packet).user as *const ::core::ffi::c_void,
            len,
        ) as *mut zend_uchar;
        let fresh20 = p;
        p = p.offset(1);
        *fresh20 = '\0' as i32 as zend_uchar;
        if php_zend_type_core::ptr_is_absent((*packet).auth_data.is_null()) {
            (*packet).auth_data_len = 0 as size_t;
        }
        if (*packet).auth_data_len > 0xff as size_t {
            let msg: *const ::core::ffi::c_char = b"Authentication data too long. Won't fit into the buffer and will be truncated. Authentication will thus fail\0"
                as *const u8 as *const ::core::ffi::c_char;
            if 2000 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2000 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    msg,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                msg,
            );
            return 0 as size_t;
        }
        *(p as *mut int8_t) = (*packet).auth_data_len as int8_t;
        p = p.offset(1);
        if (::core::mem::size_of::<[zend_uchar; 5397]>() as usize)
            < (*packet)
                .auth_data_len
                .wrapping_add(p.offset_from(&raw mut buffer as *mut zend_uchar)
                    as ::core::ffi::c_long as size_t)
        {
            DBG_ERR(
                b"the stack buffer was not enough!!\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as size_t;
        }
        if php_zend_type_core::value_is_nonzero((*packet).auth_data_len) {
            p = zend_mempcpy(
                p as *mut ::core::ffi::c_void,
                (*packet).auth_data as *const ::core::ffi::c_void,
                (*packet).auth_data_len,
            ) as *mut zend_uchar;
        }
        if php_zend_type_core::value_is_positive((*packet).db_len) {
            let mut real_db_len: size_t = if (1024 as size_t) < (*packet).db_len {
                1024 as size_t
            } else {
                (*packet).db_len
            };
            p = zend_mempcpy(
                p as *mut ::core::ffi::c_void,
                (*packet).db as *const ::core::ffi::c_void,
                real_db_len,
            ) as *mut zend_uchar;
            let fresh21 = p;
            p = p.offset(1);
            *fresh21 = '\0' as i32 as zend_uchar;
        } else if (*packet).is_change_user_packet {
            let fresh22 = p;
            p = p.offset(1);
            *fresh22 = '\0' as i32 as zend_uchar;
        }
        if (*packet).is_change_user_packet {
            if php_zend_type_core::value_is_nonzero((*packet).charset_no) {
                let mut def_temp: uint32_t = (*packet).charset_no as uint32_t;
                *p = def_temp as zend_uchar;
                *p.offset(1 as ::core::ffi::c_int as isize) =
                    (def_temp >> 8 as ::core::ffi::c_int) as zend_uchar;
                p = p.offset(2 as ::core::ffi::c_int as isize);
            }
        }
        if php_zend_type_core::ptr_is_present((*packet).auth_plugin_name.is_null()) {
            len = if strlen((*packet).auth_plugin_name)
                < (::core::mem::size_of::<[zend_uchar; 5397]>() as usize)
                    .wrapping_sub(p.offset_from(&raw mut buffer as *mut zend_uchar)
                        as ::core::ffi::c_long as usize)
                    .wrapping_sub(1 as usize)
            {
                strlen((*packet).auth_plugin_name)
            } else {
                (::core::mem::size_of::<[zend_uchar; 5397]>() as size_t)
                    .wrapping_sub(p.offset_from(&raw mut buffer as *mut zend_uchar)
                        as ::core::ffi::c_long as size_t)
                    .wrapping_sub(1 as size_t)
            };
            p = zend_mempcpy(
                p as *mut ::core::ffi::c_void,
                (*packet).auth_plugin_name as *const ::core::ffi::c_void,
                len,
            ) as *mut zend_uchar;
            let fresh23 = p;
            p = p.offset(1);
            *fresh23 = '\0' as i32 as zend_uchar;
        }
        if php_zend_type_core::ptr_is_present((*packet).connect_attr.is_null()) && zend_hash_num_elements((*packet).connect_attr) != 0
        {
            let mut ca_payload_len: size_t = 0 as size_t;
            let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut entry_value: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = (*packet).connect_attr;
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
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    key = (*_p).key as *mut zend_string;
                    entry_value = _z;
                    if php_zend_type_core::ptr_is_present(key.is_null()) {
                        let mut value_len: size_t = (*(*entry_value).value.str_0).len;
                        ca_payload_len = ca_payload_len.wrapping_add(
                            php_mysqlnd_net_store_length_size((*key).len as uint64_t),
                        );
                        ca_payload_len = ca_payload_len.wrapping_add((*key).len);
                        ca_payload_len = ca_payload_len
                            .wrapping_add(php_mysqlnd_net_store_length_size(value_len as uint64_t));
                        ca_payload_len = ca_payload_len.wrapping_add(value_len);
                    }
                }
                _p = _p.offset(1);
            }
            if ::core::mem::size_of::<[zend_uchar; 5397]>() as usize
                >= ca_payload_len
                    .wrapping_add(php_mysqlnd_net_store_length_size(
                        ca_payload_len as uint64_t,
                    ))
                    .wrapping_add(p.offset_from(&raw mut buffer as *mut zend_uchar)
                        as ::core::ffi::c_long as size_t)
            {
                p = php_mysqlnd_net_store_length(p, ca_payload_len as uint64_t);
                let mut key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut entry_value_0: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht_0: *const HashTable = (*packet).connect_attr;
                let mut _p_0: *mut Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_0: *const Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_0).nNumUsed as isize);
                while _p_0 != _end_0 as *mut Bucket {
                    let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_0 = (*_z_0).value.zv as *mut zval;
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        key_0 = (*_p_0).key as *mut zend_string;
                        entry_value_0 = _z_0;
                        if php_zend_type_core::ptr_is_present(key_0.is_null()) {
                            let mut value_len_0: size_t = (*(*entry_value_0).value.str_0).len;
                            p = php_mysqlnd_net_store_length(p, (*key_0).len as uint64_t);
                            p = zend_mempcpy(
                                p as *mut ::core::ffi::c_void,
                                &raw mut (*key_0).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                (*key_0).len,
                            ) as *mut zend_uchar;
                            p = php_mysqlnd_net_store_length(p, value_len_0 as uint64_t);
                            p = zend_mempcpy(
                                p as *mut ::core::ffi::c_void,
                                &raw mut (*(*entry_value_0).value.str_0).val
                                    as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                value_len_0,
                            ) as *mut zend_uchar;
                        }
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
        }
    }
    if (*packet).is_change_user_packet {
        let mut ret: enum_func_status = FAIL;
        let payload: MYSQLND_CSTRING = st_mysqlnd_const_string {
            s: (&raw mut buffer as *mut zend_uchar as *mut ::core::ffi::c_char)
                .offset(MYSQLND_HEADER_SIZE as isize),
            l: p.offset_from(
                (&raw mut buffer as *mut zend_uchar).offset(MYSQLND_HEADER_SIZE as isize),
            ) as ::core::ffi::c_long as size_t,
        };
        let silent: ::core::ffi::c_uint = (*packet).silent as ::core::ffi::c_uint;
        ret = (*(*conn).command)
            .change_user
            .expect("non-null function pointer")(conn, payload, php_zend_type_core::value_is_nonzero(silent));
        return (if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            p.offset_from(&raw mut buffer as *mut zend_uchar) as ::core::ffi::c_long
                - 4 as ::core::ffi::c_long
        } else {
            0 as ::core::ffi::c_long
        }) as size_t;
    } else {
        let sent: size_t = (*(*pfc).data).m.send.expect("non-null function pointer")(
            pfc,
            vio,
            &raw mut buffer as *mut zend_uchar,
            (p.offset_from(&raw mut buffer as *mut zend_uchar) as ::core::ffi::c_long
                - MYSQLND_HEADER_SIZE as ::core::ffi::c_long) as size_t,
            stats,
            error_info,
        ) as size_t;
        if php_zend_type_core::value_is_zero(sent) {
            (*(*connection_state).m)
                .set
                .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
        }
        return sent;
    };
}
unsafe extern "C" fn php_mysqlnd_auth_response_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_AUTH_RESPONSE =
        _packet as *mut MYSQLND_PACKET_AUTH_RESPONSE;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(b"php_mysqlnd_auth_response_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"OK\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_OK_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            738 as ::core::ffi::c_int,
        );
    } else {
        (*packet).response_code = *(p as *mut uint8_t);
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                743 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).response_code as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    (*packet).header.size.wrapping_sub(1 as size_t),
                    &raw mut (*packet).error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_no,
                    &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char,
                );
                return PASS;
            }
            if 0xfe as ::core::ffi::c_int == (*packet).response_code as ::core::ffi::c_int {
                if (*packet).header.size > p.offset_from(buf) as ::core::ffi::c_long as size_t {
                    let mut auth_protocol_nul_byte: *const ::core::ffi::c_char = memchr(
                        p as *const ::core::ffi::c_void,
                        '\0' as i32,
                        (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t),
                    )
                        as *const ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_absent(auth_protocol_nul_byte.is_null()) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            758 as ::core::ffi::c_int,
                        );
                        current_block = 16537376382445750216;
                    } else {
                        (*packet).new_auth_protocol_len =
                            auth_protocol_nul_byte.offset_from(p as *const ::core::ffi::c_char)
                                as ::core::ffi::c_long as size_t;
                        (*packet).new_auth_protocol = mysqlnd_allocator
                            .m_pestrndup
                            .expect("non-null function pointer")(
                            p as *mut ::core::ffi::c_char,
                            (*packet).new_auth_protocol_len,
                            0 as ::core::ffi::c_int != 0,
                        );
                        p = (auth_protocol_nul_byte as *mut zend_uchar)
                            .offset(1 as ::core::ffi::c_int as isize);
                        (*packet).new_auth_protocol_data_len = (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t);
                        if php_zend_type_core::value_is_nonzero((*packet).new_auth_protocol_data_len) {
                            (*packet).new_auth_protocol_data = mysqlnd_allocator
                                .m_emalloc
                                .expect("non-null function pointer")(
                                (*packet).new_auth_protocol_data_len,
                            )
                                as *mut zend_uchar;
                            memcpy(
                                (*packet).new_auth_protocol_data as *mut ::core::ffi::c_void,
                                p as *const ::core::ffi::c_void,
                                (*packet).new_auth_protocol_data_len,
                            );
                        }
                        DBG_INF_FMT(
                            b"The server requested switching auth plugin to : %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*packet).new_auth_protocol,
                        );
                        DBG_INF_FMT(
                            b"Server salt : [%zu][%.*s]\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*packet).new_auth_protocol_data_len,
                            (*packet).new_auth_protocol_data_len as ::core::ffi::c_int,
                            (*packet).new_auth_protocol_data,
                        );
                        current_block = 17728966195399430138;
                    }
                } else {
                    current_block = 17728966195399430138;
                }
            } else {
                let mut net_len: zend_ulong = 0;
                let mut len_ll: MYSQLND_OPTIONAL_UINT64_T = st_mysqlnd_optional_uint64_t {
                    value: 0,
                    has_value: false,
                };
                len_ll = php_mysqlnd_net_field_length_ll(
                    &raw mut p,
                    (*packet)
                        .header
                        .size
                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                );
                if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        779 as ::core::ffi::c_int,
                    );
                    current_block = 16537376382445750216;
                } else {
                    (*packet).affected_rows = len_ll.value;
                    len_ll = php_mysqlnd_net_field_length_ll(
                        &raw mut p,
                        (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                    );
                    if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            785 as ::core::ffi::c_int,
                        );
                        current_block = 16537376382445750216;
                    } else {
                        (*packet).last_insert_id = len_ll.value;
                        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                            .wrapping_add(4 as size_t)
                            > (*packet).header.size)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                789 as ::core::ffi::c_int,
                            );
                            current_block = 16537376382445750216;
                        } else {
                            (*packet).server_status = (*p.offset(0 as ::core::ffi::c_int as isize)
                                as uint16_t
                                as ::core::ffi::c_int
                                + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int))
                                as uint16_t;
                            p = p.offset(2 as ::core::ffi::c_int as isize);
                            (*packet).warning_count = (*p.offset(0 as ::core::ffi::c_int as isize)
                                as uint16_t
                                as ::core::ffi::c_int
                                + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int))
                                as uint16_t;
                            p = p.offset(2 as ::core::ffi::c_int as isize);
                            if (*packet).header.size
                                > p.offset_from(buf) as ::core::ffi::c_long as size_t
                                && {
                                    net_len = php_mysqlnd_net_field_length(
                                        &raw mut p,
                                        (*packet).header.size.wrapping_sub(p.offset_from(begin)
                                            as ::core::ffi::c_long
                                            as size_t),
                                    );
                                    php_zend_type_core::value_is_nonzero(net_len)
                                }
                            {
                                if (*packet).header.size.wrapping_sub(p.offset_from(buf)
                                    as ::core::ffi::c_long
                                    as size_t)
                                    < net_len as size_t
                                {
                                    DBG_ERR_FMT(
                                        b"OK packet message length is past the packet size\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"OK packet message length is past the packet size\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return FAIL;
                                }
                                (*packet).message_len = net_len as size_t;
                                (*packet).message = mysqlnd_allocator
                                    .m_pestrndup
                                    .expect("non-null function pointer")(
                                    p as *mut ::core::ffi::c_char,
                                    (*packet).message_len,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            } else {
                                (*packet).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
                                (*packet).message_len = 0 as size_t;
                            }
                            DBG_INF_FMT(
                                b"OK packet: aff_rows=%lu last_ins_id=%lu server_status=%u warnings=%u\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*packet).affected_rows,
                                (*packet).last_insert_id,
                                (*packet).server_status as ::core::ffi::c_int,
                                (*packet).warning_count as ::core::ffi::c_int,
                            );
                            current_block = 17728966195399430138;
                        }
                    }
                }
            }
            match current_block {
                16537376382445750216 => {}
                _ => return PASS,
            }
        }
    }
    DBG_ERR_FMT(b"OK packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"AUTH_RESPONSE packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_auth_response_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_AUTH_RESPONSE = _packet as *mut MYSQLND_PACKET_AUTH_RESPONSE;
    if php_zend_type_core::ptr_is_present((*p).message.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")((*p).message as *mut ::core::ffi::c_void);
        (*p).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*p).new_auth_protocol.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*p).new_auth_protocol as *mut ::core::ffi::c_void,
        );
        (*p).new_auth_protocol = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*p).new_auth_protocol_len = 0 as size_t;
    if php_zend_type_core::ptr_is_present((*p).new_auth_protocol_data.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*p).new_auth_protocol_data as *mut ::core::ffi::c_void,
        );
        (*p).new_auth_protocol_data = ::core::ptr::null_mut::<zend_uchar>();
    }
    (*p).new_auth_protocol_data_len = 0 as size_t;
}
unsafe extern "C" fn php_mysqlnd_change_auth_response_write(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> size_t {
    let mut packet: *mut MYSQLND_PACKET_CHANGE_AUTH_RESPONSE =
        _packet as *mut MYSQLND_PACKET_CHANGE_AUTH_RESPONSE;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let mut total_packet_size: size_t = (*packet)
        .auth_data_len
        .wrapping_add(MYSQLND_HEADER_SIZE as size_t);
    let buffer: *mut zend_uchar = (if (*pfc).cmd_buffer.length >= total_packet_size {
        (*pfc).cmd_buffer.buffer as *mut ::core::ffi::c_void
    } else {
        mysqlnd_allocator
            .m_emalloc
            .expect("non-null function pointer")(total_packet_size)
    }) as *mut zend_uchar;
    let mut p: *mut zend_uchar = buffer.offset(MYSQLND_HEADER_SIZE as isize);
    DBG_ENTER(
        b"php_mysqlnd_change_auth_response_write\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_nonzero((*packet).auth_data_len) {
        p = zend_mempcpy(
            p as *mut ::core::ffi::c_void,
            (*packet).auth_data as *const ::core::ffi::c_void,
            (*packet).auth_data_len,
        ) as *mut zend_uchar;
    }
    let sent: size_t = (*(*pfc).data).m.send.expect("non-null function pointer")(
        pfc,
        vio,
        buffer,
        (p.offset_from(buffer) as ::core::ffi::c_long - MYSQLND_HEADER_SIZE as ::core::ffi::c_long)
            as size_t,
        stats,
        error_info,
    ) as size_t;
    if buffer != (*pfc).cmd_buffer.buffer {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(buffer as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_zero(sent) {
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
    }
    return sent;
}
unsafe extern "C" fn php_mysqlnd_ok_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut len_ll: MYSQLND_OPTIONAL_UINT64_T = st_mysqlnd_optional_uint64_t {
        value: 0,
        has_value: false,
    };
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_OK = _packet as *mut MYSQLND_PACKET_OK;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    let mut net_len: zend_ulong = 0;
    DBG_ENTER(b"php_mysqlnd_ok_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"OK\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_OK_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            912 as ::core::ffi::c_int,
        );
    } else {
        (*packet).field_count = *(p as *mut uint8_t);
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                917 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).field_count as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    (*packet).header.size.wrapping_sub(1 as size_t),
                    &raw mut (*packet).error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_no,
                    &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char,
                );
                return PASS;
            }
            len_ll = st_mysqlnd_optional_uint64_t {
                value: 0,
                has_value: false,
            };
            len_ll = php_mysqlnd_net_field_length_ll(
                &raw mut p,
                (*packet)
                    .header
                    .size
                    .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
            );
            if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    931 as ::core::ffi::c_int,
                );
            } else {
                (*packet).affected_rows = len_ll.value;
                len_ll = php_mysqlnd_net_field_length_ll(
                    &raw mut p,
                    (*packet)
                        .header
                        .size
                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                );
                if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        937 as ::core::ffi::c_int,
                    );
                } else {
                    (*packet).last_insert_id = len_ll.value;
                    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                        .wrapping_add(4 as size_t)
                        > (*packet).header.size) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            941 as ::core::ffi::c_int,
                        );
                    } else {
                        (*packet).server_status = (*p.offset(0 as ::core::ffi::c_int as isize)
                            as uint16_t
                            as ::core::ffi::c_int
                            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int))
                            as uint16_t;
                        p = p.offset(2 as ::core::ffi::c_int as isize);
                        (*packet).warning_count = (*p.offset(0 as ::core::ffi::c_int as isize)
                            as uint16_t
                            as ::core::ffi::c_int
                            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int))
                            as uint16_t;
                        p = p.offset(2 as ::core::ffi::c_int as isize);
                        if (*packet).header.size
                            > p.offset_from(buf) as ::core::ffi::c_long as size_t
                            && {
                                net_len = php_mysqlnd_net_field_length(
                                    &raw mut p,
                                    (*packet).header.size.wrapping_sub(p.offset_from(begin)
                                        as ::core::ffi::c_long
                                        as size_t),
                                );
                                php_zend_type_core::value_is_nonzero(net_len)
                            }
                        {
                            if (net_len == -(2 as ::core::ffi::c_int) as zend_ulong)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    952 as ::core::ffi::c_int,
                                );
                                current_block = 15606974111144428380;
                            } else {
                                (*packet).message_len = (if net_len
                                    < (buf_len as zend_ulong)
                                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long
                                            as zend_ulong)
                                {
                                    net_len
                                } else {
                                    (buf_len as zend_ulong)
                                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long
                                            as zend_ulong)
                                })
                                    as size_t;
                                (*packet).message = mysqlnd_allocator
                                    .m_pestrndup
                                    .expect("non-null function pointer")(
                                    p as *mut ::core::ffi::c_char,
                                    (*packet).message_len,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                current_block = 1847472278776910194;
                            }
                        } else {
                            (*packet).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            (*packet).message_len = 0 as size_t;
                            current_block = 1847472278776910194;
                        }
                        match current_block {
                            15606974111144428380 => {}
                            _ => {
                                DBG_INF_FMT(
                                    b"OK packet: aff_rows=%lu last_ins_id=%lu server_status=%u warnings=%u\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*packet).affected_rows,
                                    (*packet).last_insert_id,
                                    (*packet).server_status as ::core::ffi::c_int,
                                    (*packet).warning_count as ::core::ffi::c_int,
                                );
                                return PASS;
                            }
                        }
                    }
                }
            }
        }
    }
    DBG_ERR_FMT(b"OK packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"OK packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_ok_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_OK = _packet as *mut MYSQLND_PACKET_OK;
    if php_zend_type_core::ptr_is_present((*p).message.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")((*p).message as *mut ::core::ffi::c_void);
        (*p).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn php_mysqlnd_eof_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_EOF = _packet as *mut MYSQLND_PACKET_EOF;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(b"php_mysqlnd_eof_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"EOF\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_EOF_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            1013 as ::core::ffi::c_int,
        );
    } else {
        (*packet).field_count = *(p as *mut uint8_t);
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                1018 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).field_count as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    (*packet).header.size.wrapping_sub(1 as size_t),
                    &raw mut (*packet).error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_no,
                    &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char,
                );
                return PASS;
            }
            if (*packet).header.size > 1 as size_t {
                if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                    .wrapping_add(4 as size_t)
                    > (*packet).header.size) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1034 as ::core::ffi::c_int,
                    );
                    current_block = 17055471801738341006;
                } else {
                    (*packet).warning_count =
                        (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int
                            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int)) as uint16_t;
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                    (*packet).server_status =
                        (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int
                            + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int)
                                << 8 as ::core::ffi::c_int)) as uint16_t;
                    p = p.offset(2 as ::core::ffi::c_int as isize);
                    current_block = 14359455889292382949;
                }
            } else {
                (*packet).warning_count = 0 as uint16_t;
                (*packet).server_status = 0 as uint16_t;
                current_block = 14359455889292382949;
            }
            match current_block {
                17055471801738341006 => {}
                _ => {
                    DBG_INF_FMT(
                        b"EOF packet: fields=%u status=%u warnings=%u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*packet).field_count as ::core::ffi::c_int,
                        (*packet).server_status as ::core::ffi::c_int,
                        (*packet).warning_count as ::core::ffi::c_int,
                    );
                    return PASS;
                }
            }
        }
    }
    DBG_ERR_FMT(b"EOF packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"EOF packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_cmd_write(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> size_t {
    let mut packet: *mut MYSQLND_PACKET_COMMAND = _packet as *mut MYSQLND_PACKET_COMMAND;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let mut sent: size_t = 0 as size_t;
    DBG_ENTER(b"php_mysqlnd_cmd_write\0" as *const u8 as *const ::core::ffi::c_char);
    (*(*pfc).data).m.reset.expect("non-null function pointer")(pfc, stats, error_info);
    let mut _s: enum_mysqlnd_collected_stats = STAT_PACKETS_SENT_CMD;
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s.is_null())
        && _s as size_t != (*_p_s).count
    {
        let ref mut fresh16 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
        *fresh16 = (*fresh16).wrapping_add(1 as uint64_t);
    }
    let mut _s_0: enum_mysqlnd_collected_stats = STAT_PACKETS_SENT_CMD;
    let mut _p_s_0: *mut MYSQLND_STATS = stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
        && _s_0 as size_t != (*_p_s_0).count
    {
        let ref mut fresh17 = *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
        *fresh17 = (*fresh17).wrapping_add(1 as uint64_t);
    }
    if php_zend_type_core::ptr_is_absent((*packet).argument.s.is_null()) || php_zend_type_core::value_is_zero((*packet).argument.l) {
        let mut buffer: [zend_uchar; 5] = [0; 5];
        *((&raw mut buffer as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
            as *mut int8_t) = (*packet).command as int8_t;
        sent = (*(*pfc).data).m.send.expect("non-null function pointer")(
            pfc,
            vio,
            &raw mut buffer as *mut zend_uchar,
            1 as size_t,
            stats,
            error_info,
        );
    } else {
        let mut tmp_len: size_t = (*packet)
            .argument
            .l
            .wrapping_add(1 as size_t)
            .wrapping_add(MYSQLND_HEADER_SIZE as size_t);
        let mut tmp: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
        let mut p: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
        tmp = (if tmp_len > (*pfc).cmd_buffer.length {
            mysqlnd_allocator
                .m_emalloc
                .expect("non-null function pointer")(tmp_len)
        } else {
            (*pfc).cmd_buffer.buffer as *mut ::core::ffi::c_void
        }) as *mut zend_uchar;
        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            p = tmp.offset(MYSQLND_HEADER_SIZE as isize);
            *(p as *mut int8_t) = (*packet).command as int8_t;
            p = p.offset(1);
            memcpy(
                p as *mut ::core::ffi::c_void,
                (*packet).argument.s as *const ::core::ffi::c_void,
                (*packet).argument.l,
            );
            sent = (*(*pfc).data).m.send.expect("non-null function pointer")(
                pfc,
                vio,
                tmp,
                tmp_len.wrapping_sub(MYSQLND_HEADER_SIZE as size_t),
                stats,
                error_info,
            );
            if tmp != (*pfc).cmd_buffer.buffer {
                let mut _s_1: enum_mysqlnd_collected_stats = STAT_CMD_BUFFER_TOO_SMALL;
                let mut _p_s_1: *mut MYSQLND_STATS = mysqlnd_global_stats;
                if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
                    && php_zend_type_core::ptr_is_present(_p_s_1.is_null())
                    && _s_1 as size_t != (*_p_s_1).count
                {
                    let ref mut fresh18 =
                        *(&raw mut (*_p_s_1).values as *mut uint64_t).offset(_s_1 as isize);
                    *fresh18 = (*fresh18).wrapping_add(1 as uint64_t);
                }
                let mut _s_2: enum_mysqlnd_collected_stats = STAT_CMD_BUFFER_TOO_SMALL;
                let mut _p_s_2: *mut MYSQLND_STATS = stats;
                if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
                    && php_zend_type_core::ptr_is_present(_p_s_2.is_null())
                    && _s_2 as size_t != (*_p_s_2).count
                {
                    let ref mut fresh19 =
                        *(&raw mut (*_p_s_2).values as *mut uint64_t).offset(_s_2 as isize);
                    *fresh19 = (*fresh19).wrapping_add(1 as uint64_t);
                }
                mysqlnd_allocator
                    .m_efree
                    .expect("non-null function pointer")(
                    tmp as *mut ::core::ffi::c_void
                );
            }
        }
    }
    if php_zend_type_core::value_is_zero(sent) {
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
    }
    return sent;
}
unsafe extern "C" fn php_mysqlnd_rset_header_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut field_count: zend_ulong = 0;
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_RSET_HEADER = _packet as *mut MYSQLND_PACKET_RSET_HEADER;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let mut ret: enum_func_status = PASS;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    let mut len: zend_ulong = 0;
    let mut len_ll: MYSQLND_OPTIONAL_UINT64_T = st_mysqlnd_optional_uint64_t {
        value: 0,
        has_value: false,
    };
    DBG_ENTER(b"php_mysqlnd_rset_header_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"resultset header\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_RSET_HEADER_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            1140 as ::core::ffi::c_int,
        );
    } else if ERROR_MARKER == *p as ::core::ffi::c_int {
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                1149 as ::core::ffi::c_int,
            );
        } else {
            php_mysqlnd_read_error_from_line(
                p,
                (*packet).header.size.wrapping_sub(1 as size_t),
                &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                &raw mut (*packet).error_info.error_no,
                &raw mut (*packet).error_info.sqlstate as *mut ::core::ffi::c_char,
            );
            return PASS;
        }
    } else {
        field_count = php_mysqlnd_net_field_length(
            &raw mut p,
            (*packet)
                .header
                .size
                .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
        );
        if (field_count == -(2 as ::core::ffi::c_int) as zend_ulong) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                1159 as ::core::ffi::c_int,
            );
        } else {
            (*packet).field_count = field_count;
            match (*packet).field_count {
                MYSQLND_NULL_LENGTH => {
                    DBG_INF(b"LOAD LOCAL\0" as *const u8 as *const ::core::ffi::c_char);
                    len = (*packet).header.size.wrapping_sub(1 as size_t) as zend_ulong;
                    (*packet).info_or_local_file.s = mysqlnd_allocator
                        .m_emalloc
                        .expect("non-null function pointer")(
                        (len as size_t).wrapping_add(1 as size_t),
                    )
                        as *mut ::core::ffi::c_char;
                    memcpy(
                        (*packet).info_or_local_file.s as *mut ::core::ffi::c_void,
                        p as *const ::core::ffi::c_void,
                        len as size_t,
                    );
                    *(*packet).info_or_local_file.s.offset(len as isize) =
                        '\0' as i32 as ::core::ffi::c_char;
                    (*packet).info_or_local_file.l = len as size_t;
                    current_block = 16415152177862271243;
                }
                0 => {
                    DBG_INF(b"UPSERT\0" as *const u8 as *const ::core::ffi::c_char);
                    len_ll = php_mysqlnd_net_field_length_ll(
                        &raw mut p,
                        (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                    );
                    if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            1184 as ::core::ffi::c_int,
                        );
                        current_block = 13061447532882769635;
                    } else {
                        (*packet).affected_rows = len_ll.value;
                        len_ll =
                            php_mysqlnd_net_field_length_ll(
                                &raw mut p,
                                (*packet).header.size.wrapping_sub(p.offset_from(begin)
                                    as ::core::ffi::c_long
                                    as size_t),
                            );
                        if !len_ll.has_value as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                1190 as ::core::ffi::c_int,
                            );
                            current_block = 13061447532882769635;
                        } else {
                            (*packet).last_insert_id = len_ll.value;
                            if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                                .wrapping_add(4 as size_t)
                                > (*packet).header.size)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    1194 as ::core::ffi::c_int,
                                );
                                current_block = 13061447532882769635;
                            } else {
                                (*packet).server_status =
                                    (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                        as ::core::ffi::c_int
                                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                            as ::core::ffi::c_int)
                                            << 8 as ::core::ffi::c_int))
                                        as uint16_t;
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                (*packet).warning_count =
                                    (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                        as ::core::ffi::c_int
                                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                            as ::core::ffi::c_int)
                                            << 8 as ::core::ffi::c_int))
                                        as uint16_t;
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                len = php_mysqlnd_net_field_length(
                                    &raw mut p,
                                    (*packet).header.size.wrapping_sub(p.offset_from(begin)
                                        as ::core::ffi::c_long
                                        as size_t),
                                );
                                if php_zend_type_core::value_is_nonzero(len) && len != MYSQLND_INVALID_NET_FIELD_LENGTH {
                                    if (*packet).header.size.wrapping_sub(p.offset_from(buf)
                                        as ::core::ffi::c_long
                                        as size_t)
                                        < len as size_t
                                    {
                                        let mut local_file_name_over_read: size_t =
                                            (p.offset_from(buf) as ::core::ffi::c_long as size_t)
                                                .wrapping_sub((*packet).header.size)
                                                .wrapping_add(len as size_t);
                                        DBG_ERR_FMT(
                                            b"RSET_HEADER packet additional data length is past %zu bytes the packet size\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            local_file_name_over_read,
                                        );
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"RSET_HEADER packet additional data length is past %zu bytes the packet size\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            local_file_name_over_read,
                                        );
                                        return FAIL;
                                    }
                                    (*packet).info_or_local_file.s = mysqlnd_allocator
                                        .m_emalloc
                                        .expect("non-null function pointer")(
                                        (len as size_t).wrapping_add(1 as size_t),
                                    )
                                        as *mut ::core::ffi::c_char;
                                    memcpy(
                                        (*packet).info_or_local_file.s as *mut ::core::ffi::c_void,
                                        p as *const ::core::ffi::c_void,
                                        len as size_t,
                                    );
                                    *(*packet).info_or_local_file.s.offset(len as isize) =
                                        '\0' as i32 as ::core::ffi::c_char;
                                    (*packet).info_or_local_file.l = len as size_t;
                                }
                                DBG_INF_FMT(
                                    b"affected_rows=%lu last_insert_id=%lu server_status=%u warning_count=%u\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*packet).affected_rows,
                                    (*packet).last_insert_id,
                                    (*packet).server_status as ::core::ffi::c_int,
                                    (*packet).warning_count as ::core::ffi::c_int,
                                );
                                current_block = 16415152177862271243;
                            }
                        }
                    }
                }
                _ => {
                    DBG_INF(b"SELECT\0" as *const u8 as *const ::core::ffi::c_char);
                    current_block = 16415152177862271243;
                }
            }
            match current_block {
                13061447532882769635 => {}
                _ => return ret,
            }
        }
    }
    DBG_ERR_FMT(
        b"RSET_HEADER packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"RSET_HEADER packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_rset_header_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_RSET_HEADER = _packet as *mut MYSQLND_PACKET_RSET_HEADER;
    DBG_ENTER(b"php_mysqlnd_rset_header_free_mem\0" as *const u8 as *const ::core::ffi::c_char);
    mysqlnd_set_string(
        &raw mut (*p).info_or_local_file,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
}
unsafe extern "C" fn php_mysqlnd_rset_field_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_RES_FIELD = _packet as *mut MYSQLND_PACKET_RES_FIELD;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let mut total_len: size_t = 0 as size_t;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    let mut root_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: zend_ulong = 0;
    let mut meta: *mut MYSQLND_FIELD = ::core::ptr::null_mut::<MYSQLND_FIELD>();
    DBG_ENTER(b"php_mysqlnd_rset_field_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"field\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_RSET_FLD_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if (*packet).skip_parsing {
        return PASS;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            1298 as ::core::ffi::c_int,
        );
    } else if ERROR_MARKER == *p as ::core::ffi::c_int {
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                1302 as ::core::ffi::c_int,
            );
        } else {
            php_mysqlnd_read_error_from_line(
                p,
                (*packet).header.size.wrapping_sub(1 as size_t),
                &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                &raw mut (*packet).error_info.error_no,
                &raw mut (*packet).error_info.sqlstate as *mut ::core::ffi::c_char,
            );
            DBG_ERR_FMT(
                b"Server error : (%u) %s\0" as *const u8 as *const ::core::ffi::c_char,
                (*packet).error_info.error_no,
                &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
            );
            return PASS;
        }
    } else {
        if EODATA_MARKER == *p as ::core::ffi::c_int && (*packet).header.size < 8 as size_t {
            DBG_ERR(
                b"Premature EOF. That should be COM_FIELD_LIST\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature EOF in result field metadata\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAIL;
        }
        meta = (*packet).metadata;
        let mut len_0: zend_ulong = php_mysqlnd_net_field_length(
            &raw mut p,
            (*packet)
                .header
                .size
                .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
        );
        if (len_0
            > ((*packet).header.size as zend_ulong)
                .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as zend_ulong))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            current_block = 3995750950851937307;
        } else {
            if php_zend_type_core::value_is_nonzero(len_0) {
                (*meta).catalog = p as *const ::core::ffi::c_char;
                (*meta).catalog_length = len_0 as ::core::ffi::c_uint;
                p = p.offset(len_0 as isize);
                total_len = (total_len as ::core::ffi::c_ulong)
                    .wrapping_add(len_0.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong)
                    as size_t as size_t;
            } else {
                (*meta).catalog = mysqlnd_empty_string;
                (*meta).catalog_length = 0 as ::core::ffi::c_uint;
            }
            let mut len_1: zend_ulong = php_mysqlnd_net_field_length(
                &raw mut p,
                (*packet)
                    .header
                    .size
                    .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
            );
            if (len_1
                > ((*packet).header.size as zend_ulong)
                    .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as zend_ulong))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 3995750950851937307;
            } else {
                if php_zend_type_core::value_is_nonzero(len_1) {
                    (*meta).db = p as *const ::core::ffi::c_char;
                    (*meta).db_length = len_1 as ::core::ffi::c_uint;
                    p = p.offset(len_1 as isize);
                    total_len = (total_len as ::core::ffi::c_ulong)
                        .wrapping_add(len_1.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong)
                        as size_t as size_t;
                } else {
                    (*meta).db = mysqlnd_empty_string;
                    (*meta).db_length = 0 as ::core::ffi::c_uint;
                }
                let mut len_2: zend_ulong = php_mysqlnd_net_field_length(
                    &raw mut p,
                    (*packet)
                        .header
                        .size
                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                );
                if (len_2
                    > ((*packet).header.size as zend_ulong)
                        .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as zend_ulong))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 3995750950851937307;
                } else {
                    if php_zend_type_core::value_is_nonzero(len_2) {
                        (*meta).table = p as *const ::core::ffi::c_char;
                        (*meta).table_length = len_2 as ::core::ffi::c_uint;
                        p = p.offset(len_2 as isize);
                        total_len = (total_len as ::core::ffi::c_ulong).wrapping_add(
                            len_2.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
                    } else {
                        (*meta).table = mysqlnd_empty_string;
                        (*meta).table_length = 0 as ::core::ffi::c_uint;
                    }
                    let mut len_3: zend_ulong = php_mysqlnd_net_field_length(
                        &raw mut p,
                        (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(begin) as ::core::ffi::c_long as size_t),
                    );
                    if (len_3
                        > ((*packet).header.size as zend_ulong)
                            .wrapping_sub(
                                p.offset_from(begin) as ::core::ffi::c_long as zend_ulong,
                            )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block = 3995750950851937307;
                    } else {
                        if php_zend_type_core::value_is_nonzero(len_3) {
                            (*meta).org_table = p as *const ::core::ffi::c_char;
                            (*meta).org_table_length = len_3 as ::core::ffi::c_uint;
                            p = p.offset(len_3 as isize);
                            total_len = (total_len as ::core::ffi::c_ulong)
                                .wrapping_add(
                                    len_3.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong,
                                ) as size_t as size_t;
                        } else {
                            (*meta).org_table = mysqlnd_empty_string;
                            (*meta).org_table_length = 0 as ::core::ffi::c_uint;
                        }
                        let mut len_4: zend_ulong = php_mysqlnd_net_field_length(
                            &raw mut p,
                            (*packet)
                                .header
                                .size
                                .wrapping_sub(
                                    p.offset_from(begin) as ::core::ffi::c_long as size_t,
                                ),
                        );
                        if (len_4
                            > ((*packet).header.size as zend_ulong)
                                .wrapping_sub(
                                    p.offset_from(begin) as ::core::ffi::c_long as zend_ulong,
                                )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            current_block = 3995750950851937307;
                        } else {
                            if php_zend_type_core::value_is_nonzero(len_4) {
                                (*meta).name = p as *const ::core::ffi::c_char;
                                (*meta).name_length = len_4 as ::core::ffi::c_uint;
                                p = p.offset(len_4 as isize);
                                total_len = (total_len as ::core::ffi::c_ulong)
                                    .wrapping_add(
                                        len_4.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong,
                                    ) as size_t as size_t;
                            } else {
                                (*meta).name = mysqlnd_empty_string;
                                (*meta).name_length = 0 as ::core::ffi::c_uint;
                            }
                            let mut len_5: zend_ulong = php_mysqlnd_net_field_length(
                                &raw mut p,
                                (*packet)
                                    .header
                                    .size
                                    .wrapping_sub(
                                        p.offset_from(begin) as ::core::ffi::c_long as size_t,
                                    ),
                            );
                            if (len_5
                                > ((*packet).header.size as zend_ulong)
                                    .wrapping_sub(
                                        p.offset_from(begin) as ::core::ffi::c_long as zend_ulong,
                                    )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                current_block = 3995750950851937307;
                            } else {
                                if php_zend_type_core::value_is_nonzero(len_5) {
                                    (*meta).org_name = p as *const ::core::ffi::c_char;
                                    (*meta).org_name_length = len_5 as ::core::ffi::c_uint;
                                    p = p.offset(len_5 as isize);
                                    total_len = (total_len as ::core::ffi::c_ulong)
                                        .wrapping_add(
                                            len_5.wrapping_add(1 as zend_ulong) as ::core::ffi::c_ulong,
                                        ) as size_t as size_t;
                                } else {
                                    (*meta).org_name = mysqlnd_empty_string;
                                    (*meta).org_name_length = 0 as ::core::ffi::c_uint;
                                }
                                if (12 as ::core::ffi::c_int != *p as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    DBG_ERR_FMT(
                                        b"Protocol error. Server sent false length. Expected 12 got %d\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        *p as ::core::ffi::c_int,
                                    );
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Protocol error. Server sent false length. Expected 12\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                                if (p.offset_from(begin) as ::core::ffi::c_long
                                    + 12 as ::core::ffi::c_long) as size_t
                                    > (*packet).header.size
                                {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        1332 as ::core::ffi::c_int,
                                    );
                                } else {
                                    p = p.offset(1);
                                    (*meta).charsetnr = (*p
                                        .offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                        as ::core::ffi::c_int
                                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int))
                                        as uint16_t as ::core::ffi::c_uint;
                                    p = p.offset(2 as ::core::ffi::c_int as isize);
                                    (*meta).length = (*p
                                        .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                                        .wrapping_add(
                                            (*p.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                                << 8 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (*p.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                                << 16 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (*p.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                                << 24 as ::core::ffi::c_int,
                                        ) as zend_ulong;
                                    p = p.offset(4 as ::core::ffi::c_int as isize);
                                    (*meta).type_0 = *(p as *mut uint8_t)
                                        as mysqlnd_field_types;
                                    p = p.offset(1 as ::core::ffi::c_int as isize);
                                    (*meta).flags = (*p.offset(0 as ::core::ffi::c_int as isize)
                                        as uint16_t as ::core::ffi::c_int
                                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                            as ::core::ffi::c_int) << 8 as ::core::ffi::c_int))
                                        as uint16_t as ::core::ffi::c_uint;
                                    p = p.offset(2 as ::core::ffi::c_int as isize);
                                    (*meta).decimals = *(p as *mut uint8_t)
                                        as ::core::ffi::c_uint;
                                    p = p.offset(1 as ::core::ffi::c_int as isize);
                                    p = p.offset(2 as ::core::ffi::c_int as isize);
                                    if (*meta).type_0 as ::core::ffi::c_uint
                                        <= MYSQL_TYPE_INT24 as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                        && ((*meta).type_0 as ::core::ffi::c_uint
                                            != MYSQL_TYPE_TIMESTAMP as ::core::ffi::c_int
                                                as ::core::ffi::c_uint || (*meta).length == 14 as zend_ulong
                                            || (*meta).length == 8 as zend_ulong)
                                        || (*meta).type_0 as ::core::ffi::c_uint
                                            == MYSQL_TYPE_YEAR as ::core::ffi::c_int
                                                as ::core::ffi::c_uint
                                    {
                                        (*meta).flags |= NUM_FLAG as ::core::ffi::c_uint;
                                    }
                                    len = php_mysqlnd_net_field_length(
                                        &raw mut p,
                                        (*packet)
                                            .header
                                            .size
                                            .wrapping_sub(
                                                p.offset_from(begin) as ::core::ffi::c_long as size_t,
                                            ),
                                    );
                                    if len < MYSQLND_INVALID_NET_FIELD_LENGTH {
                                        DBG_ERR_FMT(
                                            b"Protocol error. Server sent default for unsupported field list\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"Protocol error. Server sent default for unsupported field list (mysqlnd_wireprotocol.c:%u)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1372 as ::core::ffi::c_int,
                                        );
                                        return FAIL;
                                    }
                                    (*meta).root = (*(*packet).memory_pool)
                                        .get_chunk
                                        .expect(
                                            "non-null function pointer",
                                        )((*packet).memory_pool, total_len)
                                        as *mut ::core::ffi::c_char;
                                    root_ptr = (*meta).root;
                                    (*meta).root_len = total_len;
                                    if ((*meta).name_length != 0 as ::core::ffi::c_uint)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (*meta).sname = zend_string_init_interned
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            (*meta).name,
                                            (*meta).name_length as size_t,
                                            0 as ::core::ffi::c_int != 0,
                                        ) as *mut zend_string;
                                        (*meta).name = &raw mut (*(*meta).sname).val
                                            as *mut ::core::ffi::c_char;
                                    } else {
                                        (*meta).sname = zend_empty_string as *mut zend_string;
                                    }
                                    if (*meta).catalog_length != 0 as ::core::ffi::c_uint {
                                        len = (*meta).catalog_length as zend_ulong;
                                        (*meta).catalog = memcpy(
                                            root_ptr as *mut ::core::ffi::c_void,
                                            (*meta).catalog as *const ::core::ffi::c_void,
                                            len as size_t,
                                        ) as *const ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(len as isize);
                                        *root_ptr = '\0' as i32 as ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(1);
                                    }
                                    if (*meta).db_length != 0 as ::core::ffi::c_uint {
                                        len = (*meta).db_length as zend_ulong;
                                        (*meta).db = memcpy(
                                            root_ptr as *mut ::core::ffi::c_void,
                                            (*meta).db as *const ::core::ffi::c_void,
                                            len as size_t,
                                        ) as *const ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(len as isize);
                                        *root_ptr = '\0' as i32 as ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(1);
                                    }
                                    if (*meta).table_length != 0 as ::core::ffi::c_uint {
                                        len = (*meta).table_length as zend_ulong;
                                        (*meta).table = memcpy(
                                            root_ptr as *mut ::core::ffi::c_void,
                                            (*meta).table as *const ::core::ffi::c_void,
                                            len as size_t,
                                        ) as *const ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(len as isize);
                                        *root_ptr = '\0' as i32 as ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(1);
                                    }
                                    if (*meta).org_table_length != 0 as ::core::ffi::c_uint {
                                        len = (*meta).org_table_length as zend_ulong;
                                        (*meta).org_table = memcpy(
                                            root_ptr as *mut ::core::ffi::c_void,
                                            (*meta).org_table as *const ::core::ffi::c_void,
                                            len as size_t,
                                        ) as *const ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(len as isize);
                                        *root_ptr = '\0' as i32 as ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(1);
                                    }
                                    if (*meta).org_name_length != 0 as ::core::ffi::c_uint {
                                        len = (*meta).org_name_length as zend_ulong;
                                        (*meta).org_name = memcpy(
                                            root_ptr as *mut ::core::ffi::c_void,
                                            (*meta).org_name as *const ::core::ffi::c_void,
                                            len as size_t,
                                        ) as *const ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(len as isize);
                                        *root_ptr = '\0' as i32 as ::core::ffi::c_char;
                                        root_ptr = root_ptr.offset(1);
                                    }
                                    DBG_INF_FMT(
                                        b"allocing root.\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    DBG_INF_FMT(
                                        b"FIELD=[%s.%s.%s]\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        if php_zend_type_core::ptr_is_present((*meta).db.is_null()) {
                                            (*meta).db
                                        } else {
                                            b"*NA*\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                        if php_zend_type_core::ptr_is_present((*meta).table.is_null()) {
                                            (*meta).table
                                        } else {
                                            b"*NA*\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                        if php_zend_type_core::ptr_is_present((*meta).name.is_null()) {
                                            (*meta).name
                                        } else {
                                            b"*NA*\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                    return PASS;
                                }
                                current_block = 70304785448304597;
                            }
                        }
                    }
                }
            }
        }
        match current_block {
            70304785448304597 => {}
            _ => {
                DBG_ERR_FMT(
                    b"Protocol error. Server sent NULL_LENGTH. The server is faulty\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Protocol error. Server sent NULL_LENGTH. The server is faulty\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAIL;
            }
        }
    }
    DBG_ERR_FMT(
        b"RSET field packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Result set field packet shorter than expected\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn set_packet_error(
    mut info: *mut MYSQLND_ERROR_INFO,
    mut err_no: ::core::ffi::c_uint,
    mut sqlstate: *const ::core::ffi::c_char,
    mut error: *const ::core::ffi::c_char,
) {
    (*info).error_no = err_no;
    strlcpy(
        &raw mut (*info).sqlstate as *mut ::core::ffi::c_char,
        sqlstate,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    );
    strlcpy(
        &raw mut (*info).error as *mut ::core::ffi::c_char,
        error,
        ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
    );
}
unsafe extern "C" fn php_mysqlnd_read_row_ex(
    mut pfc: *mut MYSQLND_PFC,
    mut vio: *mut MYSQLND_VIO,
    mut stats: *mut MYSQLND_STATS,
    mut error_info: *mut MYSQLND_ERROR_INFO,
    mut connection_state: *mut MYSQLND_CONNECTION_STATE,
    mut pool: *mut MYSQLND_MEMORY_POOL,
    mut buffer: *mut MYSQLND_ROW_BUFFER,
    data_size: *mut size_t,
) -> enum_func_status {
    let mut ret: enum_func_status = PASS;
    let mut header: MYSQLND_PACKET_HEADER = st_mysqlnd_packet_header {
        size: 0,
        packet_no: 0,
        m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
    };
    let mut p: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
    let mut prealloc_more_bytes: size_t = 0;
    DBG_ENTER(b"php_mysqlnd_read_row_ex\0" as *const u8 as *const ::core::ffi::c_char);
    prealloc_more_bytes = 1 as size_t;
    *data_size = 0 as size_t;
    if (FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_header(pfc, vio, &raw mut header, stats, error_info) as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        ret = FAIL;
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
        set_packet_error(
            error_info,
            CR_SERVER_GONE_ERROR as ::core::ffi::c_uint,
            UNKNOWN_SQLSTATE.as_ptr(),
            mysqlnd_server_gone,
        );
    } else {
        let mut buf: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
        while header.size >= MYSQLND_MAX_PACKET_SIZE as size_t {
            buf = _erealloc(
                buf as *mut ::core::ffi::c_void,
                (*data_size).wrapping_add(header.size),
            ) as *mut zend_uchar;
            p = buf.offset(*data_size as isize);
            *data_size = (*data_size).wrapping_add(header.size);
            ret = (*(*pfc).data).m.receive.expect("non-null function pointer")(
                pfc,
                vio,
                p,
                header.size,
                stats,
                error_info,
            );
            if (PASS as ::core::ffi::c_int as ::core::ffi::c_uint != ret as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                DBG_ERR(b"Empty row packet body\0" as *const u8 as *const ::core::ffi::c_char);
                (*(*connection_state).m)
                    .set
                    .expect("non-null function pointer")(
                    connection_state, CONN_QUIT_SENT
                );
                set_packet_error(
                    error_info,
                    CR_SERVER_GONE_ERROR as ::core::ffi::c_uint,
                    UNKNOWN_SQLSTATE.as_ptr(),
                    mysqlnd_server_gone,
                );
                _efree(buf as *mut ::core::ffi::c_void);
                return FAIL;
            }
            if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                == mysqlnd_read_header(pfc, vio, &raw mut header, stats, error_info)
                    as ::core::ffi::c_uint
            {
                _efree(buf as *mut ::core::ffi::c_void);
                return FAIL;
            }
        }
        (*buffer).ptr = (*pool).get_chunk.expect("non-null function pointer")(
            pool,
            (*data_size)
                .wrapping_add(header.size)
                .wrapping_add(prealloc_more_bytes),
        );
        if php_zend_type_core::ptr_is_present(buf.is_null()) {
            memcpy((*buffer).ptr, buf as *const ::core::ffi::c_void, *data_size);
            _efree(buf as *mut ::core::ffi::c_void);
        }
        p = ((*buffer).ptr as *mut zend_uchar).offset(*data_size as isize);
        *data_size = (*data_size).wrapping_add(header.size);
        ret = (*(*pfc).data).m.receive.expect("non-null function pointer")(
            pfc,
            vio,
            p,
            header.size,
            stats,
            error_info,
        );
        if (PASS as ::core::ffi::c_int as ::core::ffi::c_uint != ret as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            DBG_ERR(b"Empty row packet body\0" as *const u8 as *const ::core::ffi::c_char);
            (*(*connection_state).m)
                .set
                .expect("non-null function pointer")(connection_state, CONN_QUIT_SENT);
            set_packet_error(
                error_info,
                CR_SERVER_GONE_ERROR as ::core::ffi::c_uint,
                UNKNOWN_SQLSTATE.as_ptr(),
                mysqlnd_server_gone,
            );
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_rowp_read_binary_protocol(
    mut row_buffer: *mut MYSQLND_ROW_BUFFER,
    mut fields: *mut zval,
    field_count: ::core::ffi::c_uint,
    fields_metadata: *const MYSQLND_FIELD,
    as_int_or_float: bool,
    stats: *mut MYSQLND_STATS,
) -> enum_func_status {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut rbs: size_t = (*row_buffer).size;
    let mut rbp: *const zend_uchar = (*row_buffer).ptr as *const zend_uchar;
    let mut p: *const zend_uchar = rbp;
    let mut null_ptr: *const zend_uchar = ::core::ptr::null::<zend_uchar>();
    let mut bit: zend_uchar = 0;
    let mut current_field: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut end_field: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut start_field: *mut zval = ::core::ptr::null_mut::<zval>();
    DBG_ENTER(
        b"php_mysqlnd_rowp_read_binary_protocol\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(fields.is_null()) {
        return FAIL;
    }
    start_field = fields;
    end_field = start_field.offset(field_count as isize);
    p = p.offset(1);
    null_ptr = p;
    p = p.offset(
        field_count
            .wrapping_add(9 as ::core::ffi::c_uint)
            .wrapping_div(8 as ::core::ffi::c_uint) as isize,
    );
    bit = 4 as zend_uchar;
    i = 0 as ::core::ffi::c_uint;
    current_field = start_field;
    while current_field < end_field {
        let mut statistic: enum_mysqlnd_collected_stats = STAT_BYTES_SENT;
        let mut orig_p: *const zend_uchar = p;
        DBG_INF_FMT(
            b"Into zval=%p decoding column %u [%s.%s.%s] type=%u field->flags&unsigned=%u flags=%u is_bit=%u\0"
                as *const u8 as *const ::core::ffi::c_char,
            current_field,
            i,
            (*fields_metadata.offset(i as isize)).db,
            (*fields_metadata.offset(i as isize)).table,
            (*fields_metadata.offset(i as isize)).name,
            (*fields_metadata.offset(i as isize)).type_0 as ::core::ffi::c_uint,
            (*fields_metadata.offset(i as isize)).flags
                & UNSIGNED_FLAG as ::core::ffi::c_uint,
            (*fields_metadata.offset(i as isize)).flags,
            ((*fields_metadata.offset(i as isize)).type_0 as ::core::ffi::c_uint
                == MYSQL_TYPE_BIT as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int,
        );
        if *null_ptr as ::core::ffi::c_int & bit as ::core::ffi::c_int != 0 {
            DBG_INF(b"It's null\0" as *const u8 as *const ::core::ffi::c_char);
            (*current_field).u1.type_info = IS_NULL as uint32_t;
            statistic = STAT_BINARY_TYPE_FETCHED_NULL;
        } else {
            let mut type_0: enum_mysqlnd_field_types =
                (*fields_metadata.offset(i as isize)).type_0 as enum_mysqlnd_field_types;
            let mut row_position: size_t = p.offset_from(rbp) as ::core::ffi::c_long as size_t;
            if rbs <= row_position {
                j = 0 as ::core::ffi::c_uint;
                current_field = start_field;
                while j < i {
                    zval_ptr_dtor(current_field as *mut zval);
                    current_field = current_field.offset(1);
                    j = j.wrapping_add(1);
                }
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Malformed server packet. No packet space left for the field\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAIL;
            }
            mysqlnd_ps_fetch_functions[type_0 as usize]
                .func
                .expect("non-null function pointer")(
                current_field,
                fields_metadata.offset(i as isize) as *const MYSQLND_FIELD,
                rbs.wrapping_sub(row_position) as ::core::ffi::c_uint,
                &raw mut p,
            );
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                j = 0 as ::core::ffi::c_uint;
                current_field = start_field;
                while j < i {
                    zval_ptr_dtor(current_field as *mut zval);
                    current_field = current_field.offset(1);
                    j = j.wrapping_add(1);
                }
                return FAIL;
            }
            if mysqlnd_globals.collect_statistics {
                match (*fields_metadata.offset(i as isize)).type_0 as ::core::ffi::c_uint {
                    0 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DECIMAL;
                    }
                    1 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_INT8;
                    }
                    2 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_INT16;
                    }
                    3 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_INT32;
                    }
                    4 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_FLOAT;
                    }
                    5 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DOUBLE;
                    }
                    6 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_NULL;
                    }
                    7 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_TIMESTAMP;
                    }
                    8 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_INT64;
                    }
                    9 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_INT24;
                    }
                    10 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DATE;
                    }
                    11 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_TIME;
                    }
                    12 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DATETIME;
                    }
                    13 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_YEAR;
                    }
                    14 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DATE;
                    }
                    15 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_STRING;
                    }
                    16 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BIT;
                    }
                    246 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_DECIMAL;
                    }
                    247 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_ENUM;
                    }
                    248 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_SET;
                    }
                    249 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BLOB;
                    }
                    250 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BLOB;
                    }
                    251 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BLOB;
                    }
                    252 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BLOB;
                    }
                    242 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_BLOB;
                    }
                    253 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_STRING;
                    }
                    254 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_STRING;
                    }
                    255 => {
                        statistic = STAT_BINARY_TYPE_FETCHED_GEOMETRY;
                    }
                    _ => {
                        statistic = STAT_BINARY_TYPE_FETCHED_OTHER;
                    }
                }
            }
        }
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t =
                (if zval_get_type(current_field) as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
                    (*(*current_field).value.str_0).len
                } else {
                    p.offset_from(orig_p) as ::core::ffi::c_long as size_t
                }) as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = statistic;
            let mut _s2: enum_mysqlnd_collected_stats = STAT_BYTES_RECEIVED_PURE_DATA_PS;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh27 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh27 = (*fresh27).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh28 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh28 = (*fresh28).wrapping_add(v2);
            }
        }
        let mut _p_s_0: *mut MYSQLND_STATS = stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s_0.is_null()) {
            let mut v1_0: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2_0: uint64_t =
                (if zval_get_type(current_field) as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
                    (*(*current_field).value.str_0).len
                } else {
                    p.offset_from(orig_p) as ::core::ffi::c_long as size_t
                }) as uint64_t;
            let mut _s1_0: enum_mysqlnd_collected_stats = statistic;
            let mut _s2_0: enum_mysqlnd_collected_stats = STAT_BYTES_RECEIVED_PURE_DATA_PS;
            if _s1_0 as size_t != (*_p_s_0).count {
                let ref mut fresh29 =
                    *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s1_0 as isize);
                *fresh29 = (*fresh29).wrapping_add(v1_0);
            }
            if _s2_0 as size_t != (*_p_s_0).count {
                let ref mut fresh30 =
                    *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s2_0 as isize);
                *fresh30 = (*fresh30).wrapping_add(v2_0);
            }
        }
        bit = ((bit as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_uchar;
        if bit as ::core::ffi::c_int & 255 as ::core::ffi::c_int == 0 {
            bit = 1 as zend_uchar;
            null_ptr = null_ptr.offset(1);
        }
        current_field = current_field.offset(1);
        i = i.wrapping_add(1);
    }
    return PASS;
}
#[no_mangle]
pub unsafe extern "C" fn php_mysqlnd_rowp_read_text_protocol(
    mut row_buffer: *mut MYSQLND_ROW_BUFFER,
    mut fields: *mut zval,
    mut field_count: ::core::ffi::c_uint,
    mut fields_metadata: *const MYSQLND_FIELD,
    mut as_int_or_float: bool,
    mut stats: *mut MYSQLND_STATS,
) -> enum_func_status {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut current_field: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut end_field: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut start_field: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut p: *mut zend_uchar = (*row_buffer).ptr as *mut zend_uchar;
    let data_size: size_t = (*row_buffer).size;
    let packet_end: *const zend_uchar = p.offset(data_size as isize);
    DBG_ENTER(b"php_mysqlnd_rowp_read_text_protocol\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(fields.is_null()) {
        return FAIL;
    }
    start_field = fields;
    end_field = start_field.offset(field_count as isize);
    i = 0 as ::core::ffi::c_uint;
    current_field = start_field;
    while current_field < end_field {
        let mut len: zend_ulong = php_mysqlnd_net_field_length(
            &raw mut p as *mut *const zend_uchar,
            packet_end.offset_from(p) as ::core::ffi::c_long as size_t,
        );
        if len == MYSQLND_NULL_LENGTH {
            (*current_field).u1.type_info = IS_NULL as uint32_t;
        } else if len > packet_end.offset_from(p) as ::core::ffi::c_long as zend_ulong {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Malformed server packet. Field length pointing after end of packet\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            j = 0 as ::core::ffi::c_uint;
            current_field = start_field;
            while j < i {
                zval_ptr_dtor(current_field as *mut zval);
                current_field = current_field.offset(1);
                j = j.wrapping_add(1);
            }
            return FAIL;
        } else {
            let mut perm_bind: st_mysqlnd_perm_bind =
                mysqlnd_ps_fetch_functions[(*fields_metadata.offset(i as isize)).type_0 as usize];
            if mysqlnd_globals.collect_statistics {
                let mut statistic: enum_mysqlnd_collected_stats = STAT_BYTES_SENT;
                match (*fields_metadata.offset(i as isize)).type_0 as ::core::ffi::c_uint {
                    0 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DECIMAL;
                    }
                    1 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_INT8;
                    }
                    2 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_INT16;
                    }
                    3 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_INT32;
                    }
                    4 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_FLOAT;
                    }
                    5 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DOUBLE;
                    }
                    6 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_NULL;
                    }
                    7 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_TIMESTAMP;
                    }
                    8 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_INT64;
                    }
                    9 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_INT24;
                    }
                    10 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DATE;
                    }
                    11 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_TIME;
                    }
                    12 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DATETIME;
                    }
                    13 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_YEAR;
                    }
                    14 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DATE;
                    }
                    15 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_STRING;
                    }
                    16 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BIT;
                    }
                    246 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_DECIMAL;
                    }
                    247 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_ENUM;
                    }
                    248 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_SET;
                    }
                    245 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_JSON;
                    }
                    249 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BLOB;
                    }
                    250 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BLOB;
                    }
                    251 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BLOB;
                    }
                    252 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BLOB;
                    }
                    242 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_BLOB;
                    }
                    253 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_STRING;
                    }
                    254 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_STRING;
                    }
                    255 => {
                        statistic = STAT_TEXT_TYPE_FETCHED_GEOMETRY;
                    }
                    _ => {
                        statistic = STAT_TEXT_TYPE_FETCHED_OTHER;
                    }
                }
                let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
                if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null())
                {
                    let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
                    let mut v2: uint64_t = len;
                    let mut _s1: enum_mysqlnd_collected_stats = statistic;
                    let mut _s2: enum_mysqlnd_collected_stats = STAT_BYTES_RECEIVED_PURE_DATA_TEXT;
                    if _s1 as size_t != (*_p_s).count {
                        let ref mut fresh31 =
                            *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                        *fresh31 = (*fresh31).wrapping_add(v1);
                    }
                    if _s2 as size_t != (*_p_s).count {
                        let ref mut fresh32 =
                            *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                        *fresh32 = (*fresh32).wrapping_add(v2);
                    }
                }
                let mut _p_s_0: *mut MYSQLND_STATS = stats;
                if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
                    && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
                {
                    let mut v1_0: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
                    let mut v2_0: uint64_t = len;
                    let mut _s1_0: enum_mysqlnd_collected_stats = statistic;
                    let mut _s2_0: enum_mysqlnd_collected_stats =
                        STAT_BYTES_RECEIVED_PURE_DATA_TEXT;
                    if _s1_0 as size_t != (*_p_s_0).count {
                        let ref mut fresh33 =
                            *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s1_0 as isize);
                        *fresh33 = (*fresh33).wrapping_add(v1_0);
                    }
                    if _s2_0 as size_t != (*_p_s_0).count {
                        let ref mut fresh34 =
                            *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s2_0 as isize);
                        *fresh34 = (*fresh34).wrapping_add(v2_0);
                    }
                }
            }
            if (*fields_metadata.offset(i as isize)).type_0 as ::core::ffi::c_uint
                == MYSQL_TYPE_BIT as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                ps_fetch_from_1_to_8_bytes(
                    current_field,
                    fields_metadata.offset(i as isize) as *const MYSQLND_FIELD,
                    0 as ::core::ffi::c_uint,
                    &raw mut p as *mut *const zend_uchar,
                    len as ::core::ffi::c_uint,
                );
                p = p.offset(-(len as isize));
                if zval_get_type(current_field) as ::core::ffi::c_int == IS_LONG && !as_int_or_float
                {
                    let mut tmp: [::core::ffi::c_char; 22] = [0; 22];
                    let tmp_len: size_t = ap_php_snprintf(
                        &raw mut tmp as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t,
                        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        (*current_field).value.lval,
                    ) as size_t;
                    let mut __z: *mut zval = current_field;
                    let mut __s: *mut zend_string = zend_string_init(
                        &raw mut tmp as *mut ::core::ffi::c_char,
                        tmp_len,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    zval_get_type(current_field) as ::core::ffi::c_int == IS_STRING;
                }
            } else if php_zend_type_core::value_is_nonzero(as_int_or_float as ::core::ffi::c_int)
                && perm_bind.php_type == IS_LONG as ::core::ffi::c_uint
                && php_zend_type_core::flags_are_clear((*fields_metadata.offset(i as isize)).flags, ZEROFILL_FLAG as ::core::ffi::c_uint)
            {
                let mut save: zend_uchar = *p.offset(len as isize);
                *p.offset(len as isize) = '\0' as i32 as zend_uchar;
                if perm_bind.pack_len < SIZEOF_ZEND_LONG {
                    let mut v: int64_t = atoll(p as *mut ::core::ffi::c_char) as int64_t;
                    let mut __z_0: *mut zval = current_field;
                    (*__z_0).value.lval = v;
                    (*__z_0).u1.type_info = IS_LONG as uint32_t;
                } else {
                    let mut v_0: uint64_t = strtoull(
                        p as *mut ::core::ffi::c_char,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                        10 as ::core::ffi::c_int,
                    ) as uint64_t;
                    let mut uns: bool = if php_zend_type_core::flags_any_set((*fields_metadata.offset(i as isize)).flags, UNSIGNED_FLAG as ::core::ffi::c_uint)
                    {
                        TRUE
                    } else {
                        FALSE
                    } != 0;
                    if uns as ::core::ffi::c_int == TRUE && v_0 > 9223372036854775807 as uint64_t {
                        let mut __z_1: *mut zval = current_field;
                        let mut __s_0: *mut zend_string = zend_string_init(
                            p as *mut ::core::ffi::c_char,
                            len as size_t,
                            0 as ::core::ffi::c_int != 0,
                        )
                            as *mut zend_string;
                        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    } else {
                        let mut __z_2: *mut zval = current_field;
                        (*__z_2).value.lval = v_0 as zend_long;
                        (*__z_2).u1.type_info = IS_LONG as uint32_t;
                    }
                }
                *p.offset(len as isize) = save;
            } else if php_zend_type_core::value_is_nonzero(as_int_or_float as ::core::ffi::c_int)
                && perm_bind.php_type == IS_DOUBLE as ::core::ffi::c_uint
            {
                let mut save_0: zend_uchar = *p.offset(len as isize);
                *p.offset(len as isize) = '\0' as i32 as zend_uchar;
                let mut __z_3: *mut zval = current_field;
                (*__z_3).value.dval = zend_strtod(
                    p as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                );
                (*__z_3).u1.type_info = IS_DOUBLE as uint32_t;
                *p.offset(len as isize) = save_0;
            } else {
                let mut __z_4: *mut zval = current_field;
                let mut __s_1: *mut zend_string =
                    zend_string_init_fast(p as *mut ::core::ffi::c_char, len as size_t)
                        as *mut zend_string;
                (*__z_4).value.str_0 = __s_1 as *mut zend_string;
                (*__z_4).u1.type_info =
                    (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
            }
            p = p.offset(len as isize);
        }
        current_field = current_field.offset(1);
        i = i.wrapping_add(1);
    }
    return PASS;
}
unsafe extern "C" fn php_mysqlnd_rowp_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut packet: *mut MYSQLND_PACKET_ROW = _packet as *mut MYSQLND_PACKET_ROW;
    let mut error_info: *mut MYSQLND_ERROR_INFO = &raw mut (*packet).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut p: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
    let mut ret: enum_func_status = PASS;
    let mut data_size: size_t = 0 as size_t;
    DBG_ENTER(b"php_mysqlnd_rowp_read\0" as *const u8 as *const ::core::ffi::c_char);
    ret = php_mysqlnd_read_row_ex(
        pfc,
        vio,
        stats,
        error_info,
        &raw mut (*conn).state,
        (*packet).result_set_memory_pool,
        &raw mut (*packet).row_buffer,
        &raw mut data_size,
    );
    if !(FAIL as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint) {
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = (4 as size_t).wrapping_add((*packet).header.size) as uint64_t;
            let mut v2: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats =
                packet_type_to_statistic_byte_count[PROT_ROW_PACKET as ::core::ffi::c_int as usize];
            let mut _s2: enum_mysqlnd_collected_stats = packet_type_to_statistic_packet_count
                [PROT_ROW_PACKET as ::core::ffi::c_int as usize];
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh10 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh10 = (*fresh10).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh11 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh11 = (*fresh11).wrapping_add(v2);
            }
        }
        let mut _p_s_0: *mut MYSQLND_STATS = stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s_0.is_null()) {
            let mut v1_0: uint64_t = (4 as size_t).wrapping_add((*packet).header.size) as uint64_t;
            let mut v2_0: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut _s1_0: enum_mysqlnd_collected_stats =
                packet_type_to_statistic_byte_count[PROT_ROW_PACKET as ::core::ffi::c_int as usize];
            let mut _s2_0: enum_mysqlnd_collected_stats = packet_type_to_statistic_packet_count
                [PROT_ROW_PACKET as ::core::ffi::c_int as usize];
            if _s1_0 as size_t != (*_p_s_0).count {
                let ref mut fresh12 =
                    *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s1_0 as isize);
                *fresh12 = (*fresh12).wrapping_add(v1_0);
            }
            if _s2_0 as size_t != (*_p_s_0).count {
                let ref mut fresh13 =
                    *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s2_0 as isize);
                *fresh13 = (*fresh13).wrapping_add(v2_0);
            }
        }
        (*packet).header.size = data_size;
        (*packet).row_buffer.size = data_size;
        p = (*packet).row_buffer.ptr as *mut zend_uchar;
        if ERROR_MARKER == *p as ::core::ffi::c_int {
            ret = FAIL;
            php_mysqlnd_read_error_from_line(
                p.offset(1 as ::core::ffi::c_int as isize),
                data_size.wrapping_sub(1 as size_t),
                &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                &raw mut (*packet).error_info.error_no,
                &raw mut (*packet).error_info.sqlstate as *mut ::core::ffi::c_char,
            );
        } else if EODATA_MARKER == *p as ::core::ffi::c_int && data_size < 8 as size_t {
            (*packet).eof = php_zend_type_core::value_is_nonzero(TRUE);
            p = p.offset(1);
            if data_size >= 5 as size_t {
                (*packet).warning_count =
                    (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int
                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int)) as uint16_t;
                p = p.offset(2 as ::core::ffi::c_int as isize);
                (*packet).server_status =
                    (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int
                        + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int)) as uint16_t;
                DBG_INF_FMT(
                    b"server_status=%u warning_count=%u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*packet).server_status as ::core::ffi::c_int,
                    (*packet).warning_count as ::core::ffi::c_int,
                );
            }
        } else {
            (*packet).eof = php_zend_type_core::value_is_nonzero(FALSE);
            let mut _s: enum_mysqlnd_collected_stats =
                (if php_zend_type_core::value_is_nonzero((*packet).binary_protocol as ::core::ffi::c_int) {
                    STAT_ROWS_FETCHED_FROM_SERVER_PS as ::core::ffi::c_int
                } else {
                    STAT_ROWS_FETCHED_FROM_SERVER_NORMAL as ::core::ffi::c_int
                }) as enum_mysqlnd_collected_stats;
            let mut _p_s_1: *mut MYSQLND_STATS = mysqlnd_global_stats;
            if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
                && php_zend_type_core::ptr_is_present(_p_s_1.is_null())
                && _s as size_t != (*_p_s_1).count
            {
                let ref mut fresh14 =
                    *(&raw mut (*_p_s_1).values as *mut uint64_t).offset(_s as isize);
                *fresh14 = (*fresh14).wrapping_add(1 as uint64_t);
            }
            let mut _s_0: enum_mysqlnd_collected_stats =
                (if php_zend_type_core::value_is_nonzero((*packet).binary_protocol as ::core::ffi::c_int) {
                    STAT_ROWS_FETCHED_FROM_SERVER_PS as ::core::ffi::c_int
                } else {
                    STAT_ROWS_FETCHED_FROM_SERVER_NORMAL as ::core::ffi::c_int
                }) as enum_mysqlnd_collected_stats;
            let mut _p_s_2: *mut MYSQLND_STATS = stats;
            if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
                && php_zend_type_core::ptr_is_present(_p_s_2.is_null())
                && _s_0 as size_t != (*_p_s_2).count
            {
                let ref mut fresh15 =
                    *(&raw mut (*_p_s_2).values as *mut uint64_t).offset(_s_0 as isize);
                *fresh15 = (*fresh15).wrapping_add(1 as uint64_t);
            }
        }
    }
    return ret;
}
unsafe extern "C" fn php_mysqlnd_stats_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut packet: *mut MYSQLND_PACKET_STATS = _packet as *mut MYSQLND_PACKET_STATS;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let mut buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    DBG_ENTER(b"php_mysqlnd_stats_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"statistics\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_STATS_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    (*packet).message.s = mysqlnd_allocator
        .m_emalloc
        .expect("non-null function pointer")(
        (*packet).header.size.wrapping_add(1 as size_t)
    ) as *mut ::core::ffi::c_char;
    memcpy(
        (*packet).message.s as *mut ::core::ffi::c_void,
        buf as *const ::core::ffi::c_void,
        (*packet).header.size,
    );
    *(*packet).message.s.offset((*packet).header.size as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    (*packet).message.l = (*packet).header.size;
    return PASS;
}
unsafe extern "C" fn php_mysqlnd_stats_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_STATS = _packet as *mut MYSQLND_PACKET_STATS;
    mysqlnd_set_string(
        &raw mut (*p).message,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
}
pub const PREPARE_RESPONSE_SIZE_41: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PREPARE_RESPONSE_SIZE_50: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
unsafe extern "C" fn php_mysqlnd_prepare_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_PREPARE_RESPONSE =
        _packet as *mut MYSQLND_PACKET_PREPARE_RESPONSE;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let mut buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *mut zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    let mut data_size: ::core::ffi::c_uint = 0;
    DBG_ENTER(b"php_mysqlnd_prepare_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"prepare\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_PREPARE_RESP_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            1924 as ::core::ffi::c_int,
        );
    } else {
        data_size = (*packet).header.size as ::core::ffi::c_uint;
        (*packet).error_code = *(p as *mut uint8_t) as ::core::ffi::c_uchar;
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                1929 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).error_code as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    data_size.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
                    &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_info.error_no,
                    &raw mut (*packet).error_info.sqlstate as *mut ::core::ffi::c_char,
                );
                return PASS;
            }
            if data_size != PREPARE_RESPONSE_SIZE_41 as ::core::ffi::c_uint
                && data_size != PREPARE_RESPONSE_SIZE_50 as ::core::ffi::c_uint
                && !(data_size > PREPARE_RESPONSE_SIZE_50 as ::core::ffi::c_uint)
            {
                DBG_ERR_FMT(
                    b"Wrong COM_STMT_PREPARE response size. Received %u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    data_size,
                );
                zend_error(
                    E_WARNING,
                    b"Wrong COM_STMT_PREPARE response size. Received %u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    data_size,
                );
                return FAIL;
            }
            if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(8 as size_t)
                > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1949 as ::core::ffi::c_int,
                );
            } else {
                (*packet).stmt_id = (*p.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*p.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p.offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as zend_ulong;
                p = p.offset(4 as ::core::ffi::c_int as isize);
                (*packet).field_count = (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                    as ::core::ffi::c_int
                    + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                        as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int))
                    as uint16_t as ::core::ffi::c_uint;
                p = p.offset(2 as ::core::ffi::c_int as isize);
                (*packet).param_count = (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                    as ::core::ffi::c_int
                    + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                        as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int))
                    as uint16_t as ::core::ffi::c_uint;
                p = p.offset(2 as ::core::ffi::c_int as isize);
                if data_size > 9 as ::core::ffi::c_uint {
                    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                        .wrapping_add(3 as size_t)
                        > (*packet).header.size) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            1962 as ::core::ffi::c_int,
                        );
                        current_block = 16176361990119486429;
                    } else {
                        p = p.offset(1);
                        (*packet).warning_count =
                            (*p.offset(0 as ::core::ffi::c_int as isize) as uint16_t
                                as ::core::ffi::c_int
                                + ((*p.offset(1 as ::core::ffi::c_int as isize) as uint16_t
                                    as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int))
                                as uint16_t as ::core::ffi::c_uint;
                        current_block = 8845338526596852646;
                    }
                } else {
                    current_block = 8845338526596852646;
                }
                match current_block {
                    16176361990119486429 => {}
                    _ => {
                        DBG_INF_FMT(
                            b"Prepare packet read: stmt_id=%lu fields=%u params=%u\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*packet).stmt_id,
                            (*packet).field_count,
                            (*packet).param_count,
                        );
                        return PASS;
                    }
                }
            }
        }
    }
    DBG_ERR_FMT(
        b"PREPARE packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"PREPARE packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_chg_user_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_CHG_USER_RESPONSE =
        _packet as *mut MYSQLND_PACKET_CHG_USER_RESPONSE;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let mut buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *mut zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(b"php_mysqlnd_chg_user_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"change user response\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_CHG_USER_RESP_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            2003 as ::core::ffi::c_int,
        );
    } else {
        (*packet).response_code = *(p as *mut uint8_t) as uint32_t;
        p = p.offset(1);
        if php_zend_type_core::value_is_one((*packet).header.size)
            && *buf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == EODATA_MARKER
            && php_zend_type_core::flags_any_set((*packet).server_capabilities as ::core::ffi::c_int, CLIENT_SECURE_CONNECTION)
        {
            (*packet).server_asked_323_auth = php_zend_type_core::value_is_nonzero(TRUE);
            return FAIL;
        }
        if ERROR_MARKER as uint32_t == (*packet).response_code {
            php_mysqlnd_read_error_from_line(
                p,
                (*packet).header.size.wrapping_sub(1 as size_t),
                &raw mut (*packet).error_info.error as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                &raw mut (*packet).error_info.error_no,
                &raw mut (*packet).error_info.sqlstate as *mut ::core::ffi::c_char,
            );
        }
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                2028 as ::core::ffi::c_int,
            );
        } else {
            if (*packet).response_code == 0xfe as uint32_t
                && (*packet).header.size > p.offset_from(buf) as ::core::ffi::c_long as size_t
            {
                let mut auth_protocol_nul_byte: *const ::core::ffi::c_char = memchr(
                    p as *const ::core::ffi::c_void,
                    '\0' as i32,
                    (*packet)
                        .header
                        .size
                        .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t),
                )
                    as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(auth_protocol_nul_byte.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2033 as ::core::ffi::c_int,
                    );
                    current_block = 3744559448255300212;
                } else {
                    (*packet).new_auth_protocol_len =
                        auth_protocol_nul_byte.offset_from(p as *const ::core::ffi::c_char)
                            as ::core::ffi::c_long as size_t;
                    (*packet).new_auth_protocol = mysqlnd_allocator
                        .m_pestrndup
                        .expect("non-null function pointer")(
                        p as *mut ::core::ffi::c_char,
                        (*packet).new_auth_protocol_len,
                        0 as ::core::ffi::c_int != 0,
                    );
                    p = (auth_protocol_nul_byte as *mut zend_uchar)
                        .offset(1 as ::core::ffi::c_int as isize);
                    (*packet).new_auth_protocol_data_len = (*packet)
                        .header
                        .size
                        .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t);
                    if php_zend_type_core::value_is_nonzero((*packet).new_auth_protocol_data_len) {
                        (*packet).new_auth_protocol_data = mysqlnd_allocator
                            .m_emalloc
                            .expect("non-null function pointer")(
                            (*packet).new_auth_protocol_data_len,
                        )
                            as *mut zend_uchar;
                        memcpy(
                            (*packet).new_auth_protocol_data as *mut ::core::ffi::c_void,
                            p as *const ::core::ffi::c_void,
                            (*packet).new_auth_protocol_data_len,
                        );
                    }
                    DBG_INF_FMT(
                        b"The server requested switching auth plugin to : %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*packet).new_auth_protocol,
                    );
                    DBG_INF_FMT(
                        b"Server salt : [%*s]\0" as *const u8 as *const ::core::ffi::c_char,
                        (*packet).new_auth_protocol_data_len as ::core::ffi::c_int,
                        (*packet).new_auth_protocol_data,
                    );
                    current_block = 11913429853522160501;
                }
            } else {
                current_block = 11913429853522160501;
            }
            match current_block {
                3744559448255300212 => {}
                _ => return PASS,
            }
        }
    }
    DBG_ERR_FMT(
        b"CHANGE_USER packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"CHANGE_USER packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_chg_user_free_mem(mut _packet: *mut ::core::ffi::c_void) {
    let mut p: *mut MYSQLND_PACKET_CHG_USER_RESPONSE =
        _packet as *mut MYSQLND_PACKET_CHG_USER_RESPONSE;
    if php_zend_type_core::ptr_is_present((*p).new_auth_protocol.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*p).new_auth_protocol as *mut ::core::ffi::c_void,
        );
        (*p).new_auth_protocol = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*p).new_auth_protocol_len = 0 as size_t;
    if php_zend_type_core::ptr_is_present((*p).new_auth_protocol_data.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*p).new_auth_protocol_data as *mut ::core::ffi::c_void,
        );
        (*p).new_auth_protocol_data = ::core::ptr::null_mut::<zend_uchar>();
    }
    (*p).new_auth_protocol_data_len = 0 as size_t;
}
unsafe extern "C" fn php_mysqlnd_sha256_pk_request_write(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> size_t {
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut buffer: [zend_uchar; 5] = [0; 5];
    let mut sent: size_t = 0;
    DBG_ENTER(b"php_mysqlnd_sha256_pk_request_write\0" as *const u8 as *const ::core::ffi::c_char);
    *((&raw mut buffer as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
        as *mut int8_t) = '\u{1}' as i32 as int8_t;
    sent = (*(*pfc).data).m.send.expect("non-null function pointer")(
        pfc,
        vio,
        &raw mut buffer as *mut zend_uchar,
        1 as size_t,
        stats,
        error_info,
    );
    return sent;
}
unsafe extern "C" fn php_mysqlnd_sha256_pk_request_response_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut packet: *mut MYSQLND_PACKET_SHA256_PK_REQUEST_RESPONSE =
        _packet as *mut MYSQLND_PACKET_SHA256_PK_REQUEST_RESPONSE;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(
        b"php_mysqlnd_sha256_pk_request_response_read\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"SHA256_PK_REQUEST_RESPONSE\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_SHA256_PK_REQUEST_RESPONSE_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            2119 as ::core::ffi::c_int,
        );
    } else {
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                2122 as ::core::ffi::c_int,
            );
        } else {
            (*packet).public_key_len = (*packet)
                .header
                .size
                .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t);
            (*packet).public_key = mysqlnd_allocator
                .m_emalloc
                .expect("non-null function pointer")(
                (*packet).public_key_len.wrapping_add(1 as size_t),
            ) as *mut zend_uchar;
            memcpy(
                (*packet).public_key as *mut ::core::ffi::c_void,
                p as *const ::core::ffi::c_void,
                (*packet).public_key_len,
            );
            *(*packet)
                .public_key
                .offset((*packet).public_key_len as isize) = '\0' as i32 as zend_uchar;
            return PASS;
        }
    }
    DBG_ERR_FMT(b"OK packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"SHA256_PK_REQUEST_RESPONSE packet shorter than expected\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return FAIL;
}
unsafe extern "C" fn php_mysqlnd_sha256_pk_request_response_free_mem(
    mut _packet: *mut ::core::ffi::c_void,
) {
    let mut p: *mut MYSQLND_PACKET_SHA256_PK_REQUEST_RESPONSE =
        _packet as *mut MYSQLND_PACKET_SHA256_PK_REQUEST_RESPONSE;
    if php_zend_type_core::ptr_is_present((*p).public_key.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*p).public_key as *mut ::core::ffi::c_void
        );
        (*p).public_key = ::core::ptr::null_mut::<zend_uchar>();
    }
    (*p).public_key_len = 0 as size_t;
}
unsafe extern "C" fn php_mysqlnd_cached_sha2_result_write(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> size_t {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut packet: *mut MYSQLND_PACKET_CACHED_SHA2_RESULT =
        _packet as *mut MYSQLND_PACKET_CACHED_SHA2_RESULT;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut use_heap: bool = false;
    use_heap = ((4 as size_t)
        .wrapping_add((*packet).password_len)
        .wrapping_add(1 as size_t)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    let mut buffer: *mut zend_uchar = (if php_zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (4 as size_t)
                        .wrapping_add((*packet).password_len)
                        .wrapping_add(1 as size_t),
                )
            } else {
                _emalloc_huge(
                    (4 as size_t)
                        .wrapping_add((*packet).password_len)
                        .wrapping_add(1 as size_t),
                )
            }
        } else {
            _emalloc(
                (4 as size_t)
                    .wrapping_add((*packet).password_len)
                    .wrapping_add(1 as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (4 as size_t)
                .wrapping_add((*packet).password_len)
                .wrapping_add(1 as size_t) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut zend_uchar;
    let mut sent: size_t = 0;
    DBG_ENTER(b"php_mysqlnd_cached_sha2_result_write\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::value_is_one((*packet).request as ::core::ffi::c_int) {
        *(buffer.offset(4 as ::core::ffi::c_int as isize) as *mut int8_t) =
            '\u{2}' as i32 as int8_t;
        sent = (*(*pfc).data).m.send.expect("non-null function pointer")(
            pfc,
            vio,
            buffer,
            1 as size_t,
            stats,
            error_info,
        );
    } else {
        if php_zend_type_core::value_is_nonzero((*packet).password_len) {
            memcpy(
                buffer.offset(MYSQLND_HEADER_SIZE as isize) as *mut ::core::ffi::c_void,
                (*packet).password as *const ::core::ffi::c_void,
                (*packet).password_len,
            );
        }
        sent = (*(*pfc).data).m.send.expect("non-null function pointer")(
            pfc,
            vio,
            buffer,
            (*packet).password_len,
            stats,
            error_info,
        );
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(buffer as *mut ::core::ffi::c_void);
    }
    return sent;
}
unsafe extern "C" fn php_mysqlnd_cached_sha2_result_read(
    mut conn: *mut MYSQLND_CONN_DATA,
    mut _packet: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut current_block: u64;
    let mut packet: *mut MYSQLND_PACKET_CACHED_SHA2_RESULT =
        _packet as *mut MYSQLND_PACKET_CACHED_SHA2_RESULT;
    let mut error_info: *mut MYSQLND_ERROR_INFO = (*conn).error_info;
    let mut pfc: *mut MYSQLND_PFC = (*conn).protocol_frame_codec;
    let mut vio: *mut MYSQLND_VIO = (*conn).vio;
    let mut stats: *mut MYSQLND_STATS = (*conn).stats;
    let mut connection_state: *mut MYSQLND_CONNECTION_STATE = &raw mut (*conn).state;
    let buf_len: size_t = (*pfc).cmd_buffer.length;
    let buf: *mut zend_uchar = (*pfc).cmd_buffer.buffer;
    let mut p: *const zend_uchar = buf;
    let begin: *const zend_uchar = buf;
    DBG_ENTER(b"php_mysqlnd_cached_sha2_result_read\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_read_packet_header_and_body(
            &raw mut (*packet).header,
            pfc,
            vio,
            stats,
            error_info,
            connection_state,
            buf,
            buf_len,
            b"PROT_CACHED_SHA2_RESULT_PACKET\0" as *const u8 as *const ::core::ffi::c_char,
            PROT_CACHED_SHA2_RESULT_PACKET,
        ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
        > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                as *const ::core::ffi::c_char,
            2198 as ::core::ffi::c_int,
        );
    } else {
        (*packet).response_code = *(p as *mut uint8_t);
        p = p.offset(1);
        if ((p.offset_from(begin) as ::core::ffi::c_long as size_t).wrapping_add(1 as size_t)
            > (*packet).header.size) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                    as *const ::core::ffi::c_char,
                2202 as ::core::ffi::c_int,
            );
        } else {
            if ERROR_MARKER == (*packet).response_code as ::core::ffi::c_int {
                php_mysqlnd_read_error_from_line(
                    p,
                    (*packet).header.size.wrapping_sub(1 as size_t),
                    &raw mut (*packet).error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as size_t,
                    &raw mut (*packet).error_no,
                    &raw mut (*packet).sqlstate as *mut ::core::ffi::c_char,
                );
                return PASS;
            }
            if 0xfe as ::core::ffi::c_int == (*packet).response_code as ::core::ffi::c_int {
                if (*packet).header.size > p.offset_from(buf) as ::core::ffi::c_long as size_t {
                    let mut auth_protocol_nul_byte: *const ::core::ffi::c_char = memchr(
                        p as *const ::core::ffi::c_void,
                        '\0' as i32,
                        (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t),
                    )
                        as *const ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_absent(auth_protocol_nul_byte.is_null()) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            2217 as ::core::ffi::c_int,
                        );
                        current_block = 16630589709861417599;
                    } else {
                        (*packet).new_auth_protocol_len =
                            auth_protocol_nul_byte.offset_from(p as *const ::core::ffi::c_char)
                                as ::core::ffi::c_long as size_t;
                        (*packet).new_auth_protocol = mysqlnd_allocator
                            .m_pestrndup
                            .expect("non-null function pointer")(
                            p as *mut ::core::ffi::c_char,
                            (*packet).new_auth_protocol_len,
                            0 as ::core::ffi::c_int != 0,
                        );
                        p = (auth_protocol_nul_byte as *mut zend_uchar)
                            .offset(1 as ::core::ffi::c_int as isize);
                        (*packet).new_auth_protocol_data_len = (*packet)
                            .header
                            .size
                            .wrapping_sub(p.offset_from(buf) as ::core::ffi::c_long as size_t);
                        if php_zend_type_core::value_is_nonzero((*packet).new_auth_protocol_data_len) {
                            (*packet).new_auth_protocol_data = mysqlnd_allocator
                                .m_emalloc
                                .expect("non-null function pointer")(
                                (*packet).new_auth_protocol_data_len,
                            )
                                as *mut zend_uchar;
                            memcpy(
                                (*packet).new_auth_protocol_data as *mut ::core::ffi::c_void,
                                p as *const ::core::ffi::c_void,
                                (*packet).new_auth_protocol_data_len,
                            );
                        }
                        DBG_INF_FMT(
                            b"The server requested switching auth plugin to : %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*packet).new_auth_protocol,
                        );
                        DBG_INF_FMT(
                            b"Server salt : [%zu][%.*s]\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*packet).new_auth_protocol_data_len,
                            (*packet).new_auth_protocol_data_len as ::core::ffi::c_int,
                            (*packet).new_auth_protocol_data,
                        );
                        current_block = 2569451025026770673;
                    }
                } else {
                    current_block = 2569451025026770673;
                }
                match current_block {
                    16630589709861417599 => {}
                    _ => return PASS,
                }
            } else {
                if 0x1 as ::core::ffi::c_int != (*packet).response_code as ::core::ffi::c_int {
                    DBG_ERR_FMT(
                        b"Unexpected response code %d\0" as *const u8 as *const ::core::ffi::c_char,
                        (*packet).response_code as ::core::ffi::c_int,
                    );
                }
                if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                    .wrapping_add(1 as size_t)
                    > (*packet).header.size) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Premature end of data (mysqlnd_wireprotocol.c:%u)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2238 as ::core::ffi::c_int,
                    );
                } else {
                    (*packet).response_code = *(p as *mut uint8_t);
                    if ((p.offset_from(begin) as ::core::ffi::c_long as size_t)
                        .wrapping_add(2 as size_t)
                        <= (*packet).header.size) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        p = p.offset(1);
                        (*packet).result = *(p as *mut uint8_t);
                    } else {
                        (*packet).result = 0 as uint8_t;
                    }
                    return PASS;
                }
            }
        }
    }
    DBG_ERR_FMT(b"OK packet shorter than expected\0" as *const u8 as *const ::core::ffi::c_char);
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"SHA256_PK_REQUEST_RESPONSE packet shorter than expected\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return FAIL;
}
static mut packet_methods: [mysqlnd_packet_methods; 16] = unsafe {
    [
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_greet_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_greet_free_mem as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: None,
            write_to_net: Some(
                php_mysqlnd_auth_write
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> size_t,
            ),
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_auth_response_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_auth_response_free_mem
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: None,
            write_to_net: Some(
                php_mysqlnd_change_auth_response_write
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> size_t,
            ),
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_ok_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_ok_free_mem as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_eof_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: None,
            write_to_net: Some(
                php_mysqlnd_cmd_write
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> size_t,
            ),
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_rset_header_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_rset_header_free_mem
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_rset_field_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_rowp_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_stats_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_stats_free_mem as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_prepare_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_chg_user_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_chg_user_free_mem
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: None,
            write_to_net: Some(
                php_mysqlnd_sha256_pk_request_write
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> size_t,
            ),
            free_mem: None,
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_sha256_pk_request_response_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: None,
            free_mem: Some(
                php_mysqlnd_sha256_pk_request_response_free_mem
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        },
        st_mysqlnd_packet_methods {
            read_from_net: Some(
                php_mysqlnd_cached_sha2_result_read
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> enum_func_status,
            ),
            write_to_net: Some(
                php_mysqlnd_cached_sha2_result_write
                    as unsafe extern "C" fn(
                        *mut MYSQLND_CONN_DATA,
                        *mut ::core::ffi::c_void,
                    ) -> size_t,
            ),
            free_mem: None,
        },
    ]
};
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_greet_packet_pub(
    mut packet: *mut st_mysqlnd_packet_greet,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_greet_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_greet>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_GREET_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_auth_packet_pub(
    mut packet: *mut st_mysqlnd_packet_auth,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_auth_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_auth>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_AUTH_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_auth_response_packet_pub(
    mut packet: *mut st_mysqlnd_packet_auth_response,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_auth_response_packet\0" as *const u8 as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_auth_response>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_AUTH_RESP_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_change_auth_response_packet_pub(
    mut packet: *mut st_mysqlnd_packet_change_auth_response,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_change_auth_response_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_change_auth_response>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_CHANGE_AUTH_RESP_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_ok_packet_pub(
    mut packet: *mut st_mysqlnd_packet_ok,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_ok_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_ok>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_OK_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_eof_packet_pub(
    mut packet: *mut st_mysqlnd_packet_eof,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_eof_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_eof>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_EOF_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_command_packet_pub(
    mut packet: *mut st_mysqlnd_packet_command,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_command_packet\0" as *const u8 as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_command>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_CMD_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_rset_header_packet_pub(
    mut packet: *mut st_mysqlnd_packet_rset_header,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::get_rset_header_packet\0" as *const u8 as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_rset_header>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_RSET_HEADER_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_result_field_packet_pub(
    mut packet: *mut st_mysqlnd_packet_res_field,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_result_field_packet\0" as *const u8 as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_res_field>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_RSET_FLD_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_row_packet_pub(
    mut packet: *mut st_mysqlnd_packet_row,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_row_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_row>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_ROW_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_stats_packet_pub(
    mut packet: *mut st_mysqlnd_packet_stats,
) {
    DBG_ENTER(b"mysqlnd_protocol::init_stats_packet\0" as *const u8 as *const ::core::ffi::c_char);
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_stats>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_STATS_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_prepare_response_packet_pub(
    mut packet: *mut st_mysqlnd_packet_prepare_response,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_prepare_response_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_prepare_response>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_PREPARE_RESP_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_change_user_response_packet_pub(
    mut packet: *mut st_mysqlnd_packet_chg_user_resp,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_change_user_response_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_chg_user_resp>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_CHG_USER_RESP_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_sha256_pk_request_packet_pub(
    mut packet: *mut st_mysqlnd_packet_sha256_pk_request,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_sha256_pk_request_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_sha256_pk_request>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_SHA256_PK_REQUEST_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_sha256_pk_request_response_packet_pub(
    mut packet: *mut st_mysqlnd_packet_sha256_pk_request_response,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_sha256_pk_request_response_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_sha256_pk_request_response>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_SHA256_PK_REQUEST_RESPONSE_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_init_cached_sha2_result_packet_pub(
    mut packet: *mut st_mysqlnd_packet_cached_sha2_result,
) {
    DBG_ENTER(
        b"mysqlnd_protocol::init_cached_sha2_result_packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    memset(
        packet as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<st_mysqlnd_packet_cached_sha2_result>() as size_t,
    );
    (*packet).header.m = (&raw mut packet_methods as *mut mysqlnd_packet_methods)
        .offset(PROT_CACHED_SHA2_RESULT_PACKET as ::core::ffi::c_int as isize)
        as *mut mysqlnd_packet_methods;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_send_command_pub(
    mut payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    command: php_mysqlnd_server_command,
    arg: *const zend_uchar,
    arg_len: size_t,
    silent: bool,
    mut connection_state: *mut st_mysqlnd_connection_state,
    mut error_info: *mut MYSQLND_ERROR_INFO,
    mut upsert_status: *mut MYSQLND_UPSERT_STATUS,
    mut stats: *mut MYSQLND_STATS,
    mut send_close: func_mysqlnd_conn_data__send_close,
    mut send_close_ctx: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut ret: enum_func_status = PASS;
    let mut cmd_packet: MYSQLND_PACKET_COMMAND = st_mysqlnd_packet_command {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        command: COM_SLEEP,
        argument: st_mysqlnd_const_string {
            s: ::core::ptr::null::<::core::ffi::c_char>(),
            l: 0,
        },
    };
    let mut state: mysqlnd_connection_state = CONN_ALLOCED;
    DBG_ENTER(b"mysqlnd_protocol::send_command\0" as *const u8 as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"command=%s silent=%u\0" as *const u8 as *const ::core::ffi::c_char,
        mysqlnd_command_to_text[command as usize],
        silent as ::core::ffi::c_int,
    );
    DBG_INF_FMT(
        b"server_status=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*upsert_status).server_status,
    );
    DBG_INF_FMT(
        b"sending %zu bytes\0" as *const u8 as *const ::core::ffi::c_char,
        arg_len.wrapping_add(1 as size_t),
    );
    state = (*(*connection_state).m)
        .get
        .expect("non-null function pointer")(connection_state);
    match state as ::core::ffi::c_uint {
        1 => {}
        6 => {
            if 2006 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2006 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_server_gone,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
            DBG_ERR(b"Server is gone\0" as *const u8 as *const ::core::ffi::c_char);
            return FAIL;
        }
        _ => {
            if 2014 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2014 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_out_of_sync,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
            DBG_ERR_FMT(
                b"Command out of sync. State=%u\0" as *const u8 as *const ::core::ffi::c_char,
                state as ::core::ffi::c_uint,
            );
            return FAIL;
        }
    }
    (*(*upsert_status).m)
        .set_affected_rows_to_error
        .expect("non-null function pointer")(upsert_status);
    (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
    (*payload_decoder_factory)
        .m
        .init_command_packet
        .expect("non-null function pointer")(&raw mut cmd_packet);
    cmd_packet.command = command;
    if php_zend_type_core::ptr_is_present(arg.is_null()) && php_zend_type_core::value_is_nonzero(arg_len) {
        cmd_packet.argument.s = arg as *mut ::core::ffi::c_char;
        cmd_packet.argument.l = arg_len;
    }
    let mut _s: enum_mysqlnd_collected_stats =
        (STAT_COM_QUIT as ::core::ffi::c_int as ::core::ffi::c_uint)
            .wrapping_add(command as ::core::ffi::c_uint)
            .wrapping_sub(1 as ::core::ffi::c_uint) as enum_mysqlnd_collected_stats;
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s.is_null())
        && _s as size_t != (*_p_s).count
    {
        let ref mut fresh0 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
        *fresh0 = (*fresh0).wrapping_add(1 as uint64_t);
    }
    let mut _s_0: enum_mysqlnd_collected_stats =
        (STAT_COM_QUIT as ::core::ffi::c_int as ::core::ffi::c_uint)
            .wrapping_add(command as ::core::ffi::c_uint)
            .wrapping_sub(1 as ::core::ffi::c_uint) as enum_mysqlnd_collected_stats;
    let mut _p_s_0: *mut MYSQLND_STATS = stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
        && _s_0 as size_t != (*_p_s_0).count
    {
        let ref mut fresh1 = *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
        *fresh1 = (*fresh1).wrapping_add(1 as uint64_t);
    }
    if (*cmd_packet.header.m)
        .write_to_net
        .expect("non-null function pointer")(
        (*payload_decoder_factory).conn,
        &raw mut cmd_packet as *mut ::core::ffi::c_void,
    ) == 0
    {
        if !silent && (*error_info).error_no != CR_SERVER_GONE_ERROR as ::core::ffi::c_uint {
            DBG_ERR_FMT(
                b"Error while sending %s packet\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_command_to_text[command as usize],
            );
            zend_error(
                E_WARNING,
                b"Error while sending %s packet. PID=%d\0" as *const u8
                    as *const ::core::ffi::c_char,
                mysqlnd_command_to_text[command as usize],
                getpid(),
            );
        }
        (*(*connection_state).m)
            .set
            .expect("non-null function pointer")(
            connection_state as *mut MYSQLND_CONNECTION_STATE,
            CONN_QUIT_SENT,
        );
        send_close.expect("non-null function pointer")(send_close_ctx as *mut MYSQLND_CONN_DATA);
        DBG_ERR(b"Server is gone\0" as *const u8 as *const ::core::ffi::c_char);
        ret = FAIL;
    }
    DBG_INF_FMT(
        b"PACKET_FREE(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut cmd_packet,
    );
    if (*cmd_packet.header.m).free_mem.is_some() {
        (*cmd_packet.header.m)
            .free_mem
            .expect("non-null function pointer")(
            &raw mut cmd_packet as *mut ::core::ffi::c_void
        );
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_send_command_handle_OK_pub(
    payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    error_info: *mut MYSQLND_ERROR_INFO,
    upsert_status: *mut MYSQLND_UPSERT_STATUS,
    ignore_upsert_status: bool,
    last_message: *mut MYSQLND_STRING,
) -> enum_func_status {
    let mut ret: enum_func_status = FAIL;
    let mut ok_response: MYSQLND_PACKET_OK = st_mysqlnd_packet_ok {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        field_count: 0,
        affected_rows: 0,
        last_insert_id: 0,
        server_status: 0,
        warning_count: 0,
        message: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        message_len: 0,
        error: [0; 513],
        sqlstate: [0; 6],
        error_no: 0,
    };
    (*payload_decoder_factory)
        .m
        .init_ok_packet
        .expect("non-null function pointer")(&raw mut ok_response);
    DBG_ENTER(
        b"mysqlnd_protocol::send_command_handle_OK\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ret = (*ok_response.header.m)
        .read_from_net
        .expect("non-null function pointer")(
        (*payload_decoder_factory).conn,
        &raw mut ok_response as *mut ::core::ffi::c_void,
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint {
        if (*error_info).error_no != CR_SERVER_GONE_ERROR as ::core::ffi::c_uint {
            DBG_INF(b"Error while reading OK packet\0" as *const u8 as *const ::core::ffi::c_char);
            if 2027 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2027 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Malformed packet\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
        }
    } else {
        DBG_INF_FMT(b"OK from server\0" as *const u8 as *const ::core::ffi::c_char);
        if 0xff as ::core::ffi::c_int == ok_response.field_count as ::core::ffi::c_int {
            if php_zend_type_core::value_is_nonzero(ok_response.error_no) {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    ok_response.error_no,
                    &raw mut ok_response.sqlstate as *mut ::core::ffi::c_char,
                    &raw mut ok_response.error as *mut ::core::ffi::c_char,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
            ret = FAIL;
            (*upsert_status).server_status &= !SERVER_MORE_RESULTS_EXISTS as ::core::ffi::c_uint;
            (*(*upsert_status).m)
                .set_affected_rows_to_error
                .expect("non-null function pointer")(upsert_status);
        } else {
            mysqlnd_set_string(last_message, ok_response.message, ok_response.message_len);
            if !ignore_upsert_status {
                (*(*upsert_status).m)
                    .reset
                    .expect("non-null function pointer")(upsert_status);
                (*upsert_status).warning_count = ok_response.warning_count as ::core::ffi::c_uint;
                (*upsert_status).server_status = ok_response.server_status as ::core::ffi::c_uint;
                (*upsert_status).affected_rows = ok_response.affected_rows;
                (*upsert_status).last_insert_id = ok_response.last_insert_id;
            }
        }
    }
    DBG_INF_FMT(
        b"PACKET_FREE(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ok_response,
    );
    if (*ok_response.header.m).free_mem.is_some() {
        (*ok_response.header.m)
            .free_mem
            .expect("non-null function pointer")(
            &raw mut ok_response as *mut ::core::ffi::c_void
        );
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_send_command_handle_EOF_pub(
    payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    error_info: *mut MYSQLND_ERROR_INFO,
    upsert_status: *mut MYSQLND_UPSERT_STATUS,
) -> enum_func_status {
    let mut ret: enum_func_status = FAIL;
    let mut response: MYSQLND_PACKET_EOF = st_mysqlnd_packet_eof {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        field_count: 0,
        warning_count: 0,
        server_status: 0,
        error: [0; 513],
        sqlstate: [0; 6],
        error_no: 0,
    };
    (*payload_decoder_factory)
        .m
        .init_eof_packet
        .expect("non-null function pointer")(&raw mut response);
    DBG_ENTER(
        b"mysqlnd_protocol::send_command_handle_EOF\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ret = (*response.header.m)
        .read_from_net
        .expect("non-null function pointer")(
        (*payload_decoder_factory).conn,
        &raw mut response as *mut ::core::ffi::c_void,
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint {
        DBG_INF(b"Error while reading EOF packet\0" as *const u8 as *const ::core::ffi::c_char);
        if 2027 as ::core::ffi::c_int != 0 {
            (*(*error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                error_info,
                2027 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Malformed packet\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
        };
    } else if 0xff as ::core::ffi::c_int == response.field_count as ::core::ffi::c_int {
        DBG_INF_FMT(
            b"Error_no=%d SQLstate=%s Error=%s\0" as *const u8 as *const ::core::ffi::c_char,
            response.error_no,
            &raw mut response.sqlstate as *mut ::core::ffi::c_char,
            &raw mut response.error as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::value_is_nonzero(response.error_no) {
            (*(*error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                error_info,
                response.error_no,
                &raw mut response.sqlstate as *mut ::core::ffi::c_char,
                &raw mut response.error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
        };
        (*(*upsert_status).m)
            .set_affected_rows_to_error
            .expect("non-null function pointer")(upsert_status);
    } else if 0xfe as ::core::ffi::c_int != response.field_count as ::core::ffi::c_int {
        if 2027 as ::core::ffi::c_int != 0 {
            (*(*error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                error_info,
                2027 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Malformed packet\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
        };
        DBG_ERR_FMT(
            b"EOF packet expected, field count wasn't 0xFE but 0x%2X\0" as *const u8
                as *const ::core::ffi::c_char,
            response.field_count as ::core::ffi::c_int,
        );
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"EOF packet expected, field count wasn't 0xFE but 0x%2X\0" as *const u8
                as *const ::core::ffi::c_char,
            response.field_count as ::core::ffi::c_int,
        );
    } else {
        DBG_INF_FMT(b"EOF from server\0" as *const u8 as *const ::core::ffi::c_char);
    }
    DBG_INF_FMT(
        b"PACKET_FREE(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut response,
    );
    if (*response.header.m).free_mem.is_some() {
        (*response.header.m)
            .free_mem
            .expect("non-null function pointer")(
            &raw mut response as *mut ::core::ffi::c_void
        );
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_protocol_send_command_handle_response_pub(
    mut payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    ok_packet: mysqlnd_packet_type,
    silent: bool,
    command: php_mysqlnd_server_command,
    ignore_upsert_status: bool,
    mut error_info: *mut MYSQLND_ERROR_INFO,
    mut upsert_status: *mut MYSQLND_UPSERT_STATUS,
    mut last_message: *mut MYSQLND_STRING,
) -> enum_func_status {
    let mut ret: enum_func_status = FAIL;
    DBG_ENTER(
        b"mysqlnd_protocol::send_command_handle_response\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    DBG_INF_FMT(
        b"silent=%u packet=%u command=%s\0" as *const u8 as *const ::core::ffi::c_char,
        silent as ::core::ffi::c_int,
        ok_packet as ::core::ffi::c_uint,
        mysqlnd_command_to_text[command as usize],
    );
    match ok_packet as ::core::ffi::c_uint {
        4 => {
            ret = (*payload_decoder_factory)
                .m
                .send_command_handle_OK
                .expect("non-null function pointer")(
                payload_decoder_factory,
                error_info,
                upsert_status,
                ignore_upsert_status,
                last_message,
            );
        }
        5 => {
            ret = (*payload_decoder_factory)
                .m
                .send_command_handle_EOF
                .expect("non-null function pointer")(
                payload_decoder_factory,
                error_info,
                upsert_status,
            );
        }
        _ => {
            if 2027 as ::core::ffi::c_int != 0 {
                (*(*error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    error_info,
                    2027 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Malformed packet\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                (*(*error_info).m).reset.expect("non-null function pointer")(error_info);
            };
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_ERROR,
                b"Wrong response packet %u passed to the function\0" as *const u8
                    as *const ::core::ffi::c_char,
                ok_packet as ::core::ffi::c_uint,
            );
        }
    }
    if !silent && (*error_info).error_no == CR_MALFORMED_PACKET as ::core::ffi::c_uint {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error while reading %s's response packet. PID=%d\0" as *const u8
                as *const ::core::ffi::c_char,
            mysqlnd_command_to_text[command as usize],
            getpid(),
        );
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
#[no_mangle]
pub static mut mysqlnd_mysqlnd_protocol_payload_decoder_factory_methods:
    st_mysqlnd_protocol_payload_decoder_factory_methods = unsafe {
    st_mysqlnd_protocol_payload_decoder_factory_methods {
        init_greet_packet: Some(
            mysqlnd_mysqlnd_protocol_init_greet_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_greet) -> (),
        ),
        init_auth_packet: Some(
            mysqlnd_mysqlnd_protocol_init_auth_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_auth) -> (),
        ),
        init_auth_response_packet: Some(
            mysqlnd_mysqlnd_protocol_init_auth_response_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_auth_response) -> (),
        ),
        init_change_auth_response_packet: Some(
            mysqlnd_mysqlnd_protocol_init_change_auth_response_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_change_auth_response) -> (),
        ),
        init_ok_packet: Some(
            mysqlnd_mysqlnd_protocol_init_ok_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_ok) -> (),
        ),
        init_command_packet: Some(
            mysqlnd_mysqlnd_protocol_init_command_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_command) -> (),
        ),
        init_eof_packet: Some(
            mysqlnd_mysqlnd_protocol_init_eof_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_eof) -> (),
        ),
        init_rset_header_packet: Some(
            mysqlnd_mysqlnd_protocol_init_rset_header_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_rset_header) -> (),
        ),
        init_result_field_packet: Some(
            mysqlnd_mysqlnd_protocol_init_result_field_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_res_field) -> (),
        ),
        init_row_packet: Some(
            mysqlnd_mysqlnd_protocol_init_row_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_row) -> (),
        ),
        init_stats_packet: Some(
            mysqlnd_mysqlnd_protocol_init_stats_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_stats) -> (),
        ),
        init_prepare_response_packet: Some(
            mysqlnd_mysqlnd_protocol_init_prepare_response_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_prepare_response) -> (),
        ),
        init_change_user_response_packet: Some(
            mysqlnd_mysqlnd_protocol_init_change_user_response_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_chg_user_resp) -> (),
        ),
        init_sha256_pk_request_packet: Some(
            mysqlnd_mysqlnd_protocol_init_sha256_pk_request_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request) -> (),
        ),
        init_sha256_pk_request_response_packet: Some(
            mysqlnd_mysqlnd_protocol_init_sha256_pk_request_response_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request_response) -> (),
        ),
        init_cached_sha2_result_packet: Some(
            mysqlnd_mysqlnd_protocol_init_cached_sha2_result_packet_pub
                as unsafe extern "C" fn(*mut st_mysqlnd_packet_cached_sha2_result) -> (),
        ),
        send_command: Some(
            mysqlnd_mysqlnd_protocol_send_command_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
                    php_mysqlnd_server_command,
                    *const zend_uchar,
                    size_t,
                    bool,
                    *mut st_mysqlnd_connection_state,
                    *mut MYSQLND_ERROR_INFO,
                    *mut MYSQLND_UPSERT_STATUS,
                    *mut MYSQLND_STATS,
                    func_mysqlnd_conn_data__send_close,
                    *mut ::core::ffi::c_void,
                ) -> enum_func_status,
        ),
        send_command_handle_response: Some(
            mysqlnd_mysqlnd_protocol_send_command_handle_response_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
                    mysqlnd_packet_type,
                    bool,
                    php_mysqlnd_server_command,
                    bool,
                    *mut MYSQLND_ERROR_INFO,
                    *mut MYSQLND_UPSERT_STATUS,
                    *mut MYSQLND_STRING,
                ) -> enum_func_status,
        ),
        send_command_handle_OK: Some(
            mysqlnd_mysqlnd_protocol_send_command_handle_OK_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
                    *mut MYSQLND_ERROR_INFO,
                    *mut MYSQLND_UPSERT_STATUS,
                    bool,
                    *mut MYSQLND_STRING,
                ) -> enum_func_status,
        ),
        send_command_handle_EOF: Some(
            mysqlnd_mysqlnd_protocol_send_command_handle_EOF_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
                    *mut MYSQLND_ERROR_INFO,
                    *mut MYSQLND_UPSERT_STATUS,
                ) -> enum_func_status,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_protocol_payload_decoder_factory_init(
    mut conn: *mut MYSQLND_CONN_DATA,
    persistent: bool,
) -> *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY {
    let mut ret: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY =
        ::core::ptr::null_mut::<MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY>();
    DBG_ENTER(
        b"mysqlnd_protocol_payload_decoder_factory_init\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    ret = mysqlnd_mysqlnd_object_factory_methods
        .get_protocol_payload_decoder_factory
        .expect("non-null function pointer")(conn, persistent);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_protocol_payload_decoder_factory_free(
    factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
) {
    DBG_ENTER(
        b"mysqlnd_protocol_payload_decoder_factory_free\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(factory.is_null()) {
        let mut pers: bool = (*factory).persistent;
        mysqlnd_allocator
            .m_pefree
            .expect("non-null function pointer")(factory as *mut ::core::ffi::c_void, pers);
    }
}
#[inline]
unsafe extern "C" fn mysqlnd_set_string(
    mut buf: *mut MYSQLND_STRING,
    mut string: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    if php_zend_type_core::ptr_is_present((*buf).s.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")((*buf).s as *mut ::core::ffi::c_void);
        (*buf).s = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*buf).l = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_present(string.is_null()) {
        (*buf).s = mysqlnd_allocator
            .m_pestrndup
            .expect("non-null function pointer")(
            string, len, 0 as ::core::ffi::c_int != 0
        );
        (*buf).l = len;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;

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
