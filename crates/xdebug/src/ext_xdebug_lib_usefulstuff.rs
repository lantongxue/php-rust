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
extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn getcwd(
        __buf: *mut ::core::ffi::c_char,
        __size: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn flock(
        __fd: ::core::ffi::c_int,
        __operation: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn freopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
        __stream: *mut FILE,
    ) -> *mut FILE;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn lstat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    static mut core_globals: _php_core_globals;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn virtual_file_ex(
        state: *mut cwd_state,
        path: *const ::core::ffi::c_char,
        verify_path: verify_path_func,
        use_realpath: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_get_pid() -> zend_ulong;
    fn xdebug_crc32(
        string: *const ::core::ffi::c_char,
        str_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn xdebug_get_nanotime() -> uint64_t;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_join(
        delim: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        begin: ::core::ffi::c_int,
        end: ::core::ffi::c_int,
    ) -> *mut xdebug_str;
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn php_combined_lcg() -> ::core::ffi::c_double;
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
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type cwd_state = _cwd_state;
pub type verify_path_func = Option<
    unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int,
>;
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_nanotime_context {
    pub start_abs: uint64_t,
    pub last_abs: uint64_t,
    pub start_rel: uint64_t,
    pub last_rel: uint64_t,
    pub use_rel_time: ::core::ffi::c_int,
}
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_globals_t {
    pub stack: *mut xdebug_vector,
    pub fiber_stacks: *mut xdebug_hash,
    pub nanotime_context: xdebug_nanotime_context,
    pub start_nanotime: uint64_t,
    pub working_tsc_clock: ::core::ffi::c_uint,
    pub prev_memory: ::core::ffi::c_uint,
    pub output_is_tty: ::core::ffi::c_int,
    pub in_debug_info: zend_bool,
    pub error_reporting_override: zend_long,
    pub error_reporting_overridden: zend_bool,
    pub function_count: ::core::ffi::c_uint,
    pub last_eval_statement: *mut zend_string,
    pub last_exception_trace: *mut ::core::ffi::c_char,
    pub in_execution: zend_bool,
    pub in_var_serialisation: zend_bool,
    pub private_tmp: *mut ::core::ffi::c_char,
    pub control_socket_path: *mut ::core::ffi::c_char,
    pub control_socket_last_trigger: zend_long,
    pub control_socket_fd: ::core::ffi::c_int,
    pub filter_type_code_coverage: zend_long,
    pub filter_type_stack: zend_long,
    pub filter_type_tracing: zend_long,
    pub filters_code_coverage: *mut xdebug_llist,
    pub filters_stack: *mut xdebug_llist,
    pub filters_tracing: *mut xdebug_llist,
    pub php_version_compile_time: *const ::core::ffi::c_char,
    pub php_version_run_time: *const ::core::ffi::c_char,
}
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_settings_t {
    pub control_socket_granularity: ::core::ffi::c_int,
    pub control_socket_threshold_ms: zend_long,
    pub max_nesting_level: zend_long,
}
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path {
    pub elements_count: ::core::ffi::c_uint,
    pub elements_size: ::core::ffi::c_uint,
    pub elements: *mut ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
}
pub type xdebug_path = _xdebug_path;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path_info {
    pub paths_count: ::core::ffi::c_uint,
    pub paths_size: ::core::ffi::c_uint,
    pub paths: *mut *mut xdebug_path,
    pub path_hash: *mut xdebug_hash,
}
pub type xdebug_path_info = _xdebug_path_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_name {
    pub name: *mut zend_string,
    pub data: zval,
    pub is_variadic: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_func {
    pub object_class: *mut zend_string,
    pub scope_class: *mut zend_string,
    pub function: *mut zend_string,
    pub include_filename: *mut zend_string,
    pub type_0: ::core::ffi::c_int,
    pub internal: ::core::ffi::c_int,
}
pub type xdebug_func = _xdebug_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_profile {
    pub nanotime: uint64_t,
    pub nanotime_mark: uint64_t,
    pub memory: ::core::ffi::c_long,
    pub mem_mark: ::core::ffi::c_long,
    pub call_list: *mut xdebug_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _function_stack_entry {
    pub function: xdebug_func,
    pub function_nr: ::core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: ::core::ffi::c_ushort,
    pub var: *mut xdebug_var_name,
    pub return_value: *mut zval,
    pub declared_vars: *mut xdebug_llist,
    pub symbol_table: *mut HashTable,
    pub execute_data: *mut zend_execute_data,
    pub is_variadic: ::core::ffi::c_uchar,
    pub is_trampoline: ::core::ffi::c_uchar,
    pub arg_done: ::core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: ::core::ffi::c_uchar,
    pub filtered_stack: ::core::ffi::c_uchar,
    pub filtered_tracing: ::core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut ::core::ffi::c_char,
    pub code_coverage_filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub memory: ::core::ffi::c_long,
    pub prev_memory: ::core::ffi::c_long,
    pub nanotime: uint64_t,
    pub function_call_traced: bool,
    pub profile: xdebug_profile,
    pub profiler: C2RustUnnamed_16,
    pub op_array: *mut zend_op_array,
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_multi_opcode_handler_t {
    pub handler: user_opcode_handler_t,
    pub next: *mut xdebug_multi_opcode_handler_t,
}
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_globals_t {
    pub start_with_request: ::core::ffi::c_int,
    pub start_upon_error: ::core::ffi::c_int,
    pub mode_from_environment: ::core::ffi::c_int,
    pub active_execute_data: *mut zend_execute_data,
    pub active_stack_entry: *mut function_stack_entry,
    pub active_symbol_table: *mut HashTable,
    pub active_object: *mut zval,
    pub headers: *mut xdebug_llist,
    pub dumped: zend_bool,
    pub do_collect_errors: zend_bool,
    pub log_file: *mut FILE,
    pub log_opened_message_sent: zend_bool,
    pub log_open_timestring: *mut ::core::ffi::c_char,
    pub diagnosis_buffer: *mut xdebug_str,
    pub path_mapping_information: *mut xdebug_path_maps,
    pub trait_location_map: *mut xdebug_hash,
    pub original_opcode_handlers: [user_opcode_handler_t; 256],
    pub opcode_multi_handlers: [*mut xdebug_multi_opcode_handler_t; 256],
    pub opcode_handlers_set: *mut xdebug_set,
}
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_settings_t {
    pub requested_mode: *mut ::core::ffi::c_char,
    pub output_dir: *mut ::core::ffi::c_char,
    pub trigger_value: *mut ::core::ffi::c_char,
    pub file_link_format: *mut ::core::ffi::c_char,
    pub filename_format: *mut ::core::ffi::c_char,
    pub path_mapping: zend_bool,
    pub use_compression: zend_bool,
    pub display_max_children: zend_long,
    pub display_max_data: zend_long,
    pub display_max_depth: zend_long,
    pub log: *mut ::core::ffi::c_char,
    pub log_level: zend_long,
}
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_file {
    pub name: *mut zend_string,
    pub lines: *mut xdebug_hash,
    pub functions: *mut xdebug_hash,
    pub has_branch_info: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_globals_t {
    pub code_coverage_active: zend_bool,
    pub code_coverage_info: *mut xdebug_hash,
    pub code_coverage_unused: zend_bool,
    pub code_coverage_dead_code_analysis: zend_bool,
    pub code_coverage_branch_check: zend_bool,
    pub dead_code_analysis_tracker_offset: ::core::ffi::c_int,
    pub dead_code_last_start_id: ::core::ffi::c_long,
    pub code_coverage_filter_offset: ::core::ffi::c_long,
    pub prefill_function_count: size_t,
    pub prefill_class_count: size_t,
    pub previous_filename: *mut zend_string,
    pub previous_file: *mut xdebug_coverage_file,
    pub previous_mark_filename: *mut zend_string,
    pub previous_mark_file: *mut xdebug_coverage_file,
    pub paths_stack: *mut xdebug_path_info,
    pub fiber_path_info_stacks: *mut xdebug_hash,
    pub visited_branches: *mut xdebug_hash,
    pub branches: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_settings_t {
    pub dummy: ::core::ffi::c_int,
}
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_con {
    pub socket: ::core::ffi::c_int,
    pub host_type: ::core::ffi::c_int,
    pub options: *mut ::core::ffi::c_void,
    pub handler: *mut xdebug_remote_handler,
    pub buffer: *mut fd_buf,
    pub program_name: *mut zend_string,
    pub breakpoint_list: *mut xdebug_hash,
    pub function_breakpoints: *mut xdebug_hash,
    pub eval_id_lookup: *mut xdebug_hash,
    pub eval_id_sequence: ::core::ffi::c_int,
    pub line_breakpoints: *mut xdebug_llist,
    pub exception_breakpoints: *mut xdebug_hash,
    pub list: xdebug_debug_list,
    pub do_break: ::core::ffi::c_int,
    pub pending_breakpoint: *mut xdebug_brk_info,
    pub next_stack: *mut xdebug_vector,
    pub do_step: ::core::ffi::c_int,
    pub do_next: ::core::ffi::c_int,
    pub next_level: ::core::ffi::c_int,
    pub do_finish: ::core::ffi::c_int,
    pub do_connect_to_client: ::core::ffi::c_int,
    pub finish_level: ::core::ffi::c_int,
    pub finish_func_nr: ::core::ffi::c_int,
    pub send_notifications: ::core::ffi::c_int,
    pub inhibit_notifications: ::core::ffi::c_int,
    pub resolved_breakpoints: ::core::ffi::c_int,
    pub breakpoint_details: ::core::ffi::c_int,
    pub breakpoint_include_return_value: ::core::ffi::c_int,
    pub virtual_exception_value: ::core::ffi::c_int,
    pub connected_hostname: *mut ::core::ffi::c_char,
    pub connected_port: ::core::ffi::c_int,
    pub detached_message: *mut ::core::ffi::c_char,
}
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type xdebug_remote_handler = _xdebug_remote_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_remote_handler {
    pub remote_init: Option<
        unsafe extern "C" fn(*mut xdebug_con, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *mut xdebug_vector,
        ) -> ::core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_brk_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_vector,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut xdebug_brk_info,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut xdebug_con, *mut zend_string) -> ::core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut zend_string,
            ::core::ffi::c_long,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut function_stack_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type xdebug_con = _xdebug_con;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_globals_t {
    pub status: ::core::ffi::c_int,
    pub reason: ::core::ffi::c_int,
    pub lastcmd: *const ::core::ffi::c_char,
    pub lasttransid: *mut ::core::ffi::c_char,
    pub current_return_value: *mut zval,
    pub remote_connection_enabled: zend_bool,
    pub remote_connection_pid: zend_ulong,
    pub breakpoints_allowed: zend_bool,
    pub suppress_return_value_step: zend_bool,
    pub detached: zend_bool,
    pub context: xdebug_con,
    pub breakpoint_count: ::core::ffi::c_uint,
    pub no_exec: ::core::ffi::c_uint,
    pub ide_key: *mut ::core::ffi::c_char,
    pub function_count: size_t,
    pub class_count: size_t,
    pub breakable_lines_map: *mut xdebug_hash,
    pub stdout_mode: ::core::ffi::c_int,
}
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_settings_t {
    pub cloud_id: *mut ::core::ffi::c_char,
    pub cloud_shared_key: *mut ::core::ffi::c_char,
    pub client_port: zend_long,
    pub client_host: *mut ::core::ffi::c_char,
    pub discover_client_host: zend_bool,
    pub client_discovery_header: *mut ::core::ffi::c_char,
    pub connect_timeout_ms: zend_long,
    pub ide_key_setting: *mut ::core::ffi::c_char,
}
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_globals_t {
    pub do_monitor_functions: zend_bool,
    pub functions_to_monitor: *mut xdebug_hash,
    pub monitored_functions_found: *mut xdebug_llist,
    pub server: xdebug_llist,
    pub get: xdebug_llist,
    pub post: xdebug_llist,
    pub cookie: xdebug_llist,
    pub files: xdebug_llist,
    pub env: xdebug_llist,
    pub request: xdebug_llist,
    pub session: xdebug_llist,
    pub collected_errors: *mut xdebug_llist,
    pub in_at: zend_bool,
    pub last_exception_trace: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_settings_t {
    pub max_stack_frames: zend_long,
    pub show_ex_trace: zend_bool,
    pub show_error_trace: zend_bool,
    pub show_local_vars: zend_bool,
    pub force_display_errors: zend_bool,
    pub force_error_reporting: zend_long,
    pub halt_level: zend_long,
    pub cli_color: zend_long,
    pub dump_globals: zend_bool,
    pub dump_once: zend_bool,
    pub dump_undefined: zend_bool,
    pub do_scream: zend_bool,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_19,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_globals_t {
    pub active: zend_bool,
    pub profiler_start_nanotime: uint64_t,
    pub profile_file: xdebug_file,
    pub profile_filename_refs: *mut xdebug_hash,
    pub profile_last_filename_ref: ::core::ffi::c_int,
    pub php_internal_seen_before: ::core::ffi::c_int,
    pub profile_functionname_refs: *mut xdebug_hash,
    pub profile_last_functionname_ref: ::core::ffi::c_int,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_21,
    pub ptr: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_trace_handler_t {
    pub init: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *mut zend_string,
            ::core::ffi::c_long,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zval,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zend_generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut ::core::ffi::c_char,
            *mut zval,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_settings_t {
    pub trace_output_name: *mut ::core::ffi::c_char,
    pub trace_options: zend_long,
    pub trace_format: zend_long,
    pub collect_assignments: zend_bool,
    pub collect_params: zend_bool,
    pub collect_return: zend_bool,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_23,
    pub settings: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const NANOS_IN_MICROSEC: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
pub const NANOS_IN_SEC: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_is_printable(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < len {
        if *(*__ctype_b_loc())
            .offset(*str.offset(i as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
        {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_strrstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut loc: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut found: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut pos: size_t = 0 as size_t;
    loop {
        found = strstr(haystack.offset(pos as isize), needle);
        if php_zend_type_core::ptr_is_absent(found.is_null()) {
            break;
        }
        loc = found;
        pos = (found.offset_from(haystack) as ::core::ffi::c_long
            + 1 as ::core::ffi::c_long) as size_t;
    }
    return loc;
}
unsafe extern "C" fn xdebug_htoi(mut s: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut value: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    c = *s.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    if *(*__ctype_b_loc()).offset(c as isize) as ::core::ffi::c_int
        & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int = c;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    __res = tolower(c);
                }
            } else {
                __res = *(*__ctype_tolower_loc()).offset(c as isize)
                    as ::core::ffi::c_int;
            }
            __res
        });
    }
    value = (if c >= '0' as i32 && c <= '9' as i32 {
        c - '0' as i32
    } else {
        c - 'a' as i32 + 10 as ::core::ffi::c_int
    }) * 16 as ::core::ffi::c_int;
    c = *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    if *(*__ctype_b_loc()).offset(c as isize) as ::core::ffi::c_int
        & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int = c;
                    __res = (if __c < -(128 as ::core::ffi::c_int)
                        || __c > 255 as ::core::ffi::c_int
                    {
                        __c as __int32_t
                    } else {
                        *(*__ctype_tolower_loc()).offset(__c as isize)
                    }) as ::core::ffi::c_int;
                } else {
                    __res = tolower(c);
                }
            } else {
                __res = *(*__ctype_tolower_loc()).offset(c as isize)
                    as ::core::ffi::c_int;
            }
            __res
        });
    }
    value
        += if c >= '0' as i32 && c <= '9' as i32 {
            c - '0' as i32
        } else {
            c - 'a' as i32 + 10 as ::core::ffi::c_int
        };
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_raw_url_decode(
    mut str: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut dest: *mut ::core::ffi::c_char = str;
    let mut data: *mut ::core::ffi::c_char = str;
    loop {
        let fresh3 = len;
        len = len - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh3)) {
            break;
        }
        if *data as ::core::ffi::c_int == '%' as i32 && len >= 2 as ::core::ffi::c_int
            && *(*__ctype_b_loc())
                .offset(
                    *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        as isize,
                ) as ::core::ffi::c_int
                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            *dest = xdebug_htoi(data.offset(1 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_char;
            data = data.offset(2 as ::core::ffi::c_int as isize);
            len -= 2 as ::core::ffi::c_int;
        } else {
            *dest = *data;
        }
        data = data.offset(1);
        dest = dest.offset(1);
    }
    *dest = '\0' as i32 as ::core::ffi::c_char;
    return dest.offset_from(str) as ::core::ffi::c_long as ::core::ffi::c_int;
}
static mut hexchars: [::core::ffi::c_uchar; 17] = unsafe {
    ::core::mem::transmute::<
        [u8; 17],
        [::core::ffi::c_uchar; 17],
    >(*b"0123456789ABCDEF\0")
};
#[no_mangle]
pub unsafe extern "C" fn xdebug_raw_url_encode(
    mut s: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut new_length: *mut ::core::ffi::c_int,
    mut skip_slash: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut str: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    str = malloc((3 as ::core::ffi::c_int * len + 1 as ::core::ffi::c_int) as size_t)
        as *mut ::core::ffi::c_uchar;
    x = 0 as ::core::ffi::c_int;
    y = 0 as ::core::ffi::c_int;
    loop {
        let fresh0 = len;
        len = len - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        *str.offset(y as isize) = *s.offset(x as isize) as ::core::ffi::c_uchar;
        if (*str.offset(y as isize) as ::core::ffi::c_int) < '0' as i32
            && *str.offset(y as isize) as ::core::ffi::c_int != '-' as i32
            && *str.offset(y as isize) as ::core::ffi::c_int != '.' as i32
            && (*str.offset(y as isize) as ::core::ffi::c_int != '/' as i32
                || php_zend_type_core::value_is_zero(skip_slash))
            || (*str.offset(y as isize) as ::core::ffi::c_int) < 'A' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int > '9' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int != ':' as i32
            || *str.offset(y as isize) as ::core::ffi::c_int > 'Z' as i32
                && (*str.offset(y as isize) as ::core::ffi::c_int) < 'a' as i32
                && *str.offset(y as isize) as ::core::ffi::c_int != '_' as i32
                && (*str.offset(y as isize) as ::core::ffi::c_int != '\\' as i32
                    || php_zend_type_core::value_is_zero(skip_slash))
            || *str.offset(y as isize) as ::core::ffi::c_int > 'z' as i32
        {
            let fresh1 = y;
            y = y + 1;
            *str.offset(fresh1 as isize) = '%' as i32 as ::core::ffi::c_uchar;
            let fresh2 = y;
            y = y + 1;
            *str.offset(fresh2 as isize) = hexchars[(*s.offset(x as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                as usize];
            *str.offset(y as isize) = hexchars[(*s.offset(x as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int & 15 as ::core::ffi::c_int)
                as usize];
        }
        x += 1;
        y += 1;
    }
    *str.offset(y as isize) = '\0' as i32 as ::core::ffi::c_uchar;
    if php_zend_type_core::ptr_is_present(new_length.is_null()) {
        *new_length = y;
    }
    return str as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_from_url(
    mut fileurl: *mut zend_string,
) -> *mut ::core::ffi::c_char {
    let mut dfp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut efp: *const ::core::ffi::c_char = &raw mut (*fileurl).val
        as *mut ::core::ffi::c_char;
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    dfp = strdup(efp);
    fp = dfp;
    xdebug_raw_url_decode(dfp, strlen(dfp) as ::core::ffi::c_int);
    tmp = strstr(fp, b"file://\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        fp = tmp.offset(7 as ::core::ffi::c_int as isize);
        if *fp.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
            && *fp.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\0' as i32
            && *fp.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ':' as i32
        {
            fp = fp.offset(1);
        }
        ret = strdup(fp);
    } else {
        ret = strdup(&raw mut (*fileurl).val as *mut ::core::ffi::c_char);
    }
    free(dfp as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn xdebug_path_to_url(
    mut fileurl: *const ::core::ffi::c_char,
    mut fileurl_len: size_t,
) -> *mut ::core::ffi::c_char {
    let mut l: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut new_len: ::core::ffi::c_int = 0;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut encoded_fileurl: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    encoded_fileurl = xdebug_raw_url_encode(
        fileurl,
        fileurl_len as ::core::ffi::c_int,
        &raw mut new_len,
        1 as ::core::ffi::c_int,
    );
    if !strstr(fileurl, b"://\0" as *const u8 as *const ::core::ffi::c_char).is_null()
        && strstr(fileurl, b"://\0" as *const u8 as *const ::core::ffi::c_char)
            < strstr(fileurl, b"/\0" as *const u8 as *const ::core::ffi::c_char)
    {
        tmp = strdup(fileurl);
    } else if *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '/' as i32
        && *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\\' as i32
        && *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != ':' as i32
    {
        let mut new_state: cwd_state = _cwd_state {
            cwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            cwd_length: 0,
        };
        let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
        let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        result = getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t);
        if php_zend_type_core::ptr_is_absent(result.is_null()) {
            cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
        new_state.cwd = _estrdup(&raw mut cwd as *mut ::core::ffi::c_char);
        new_state.cwd_length = strlen(&raw mut cwd as *mut ::core::ffi::c_char);
        if virtual_file_ex(&raw mut new_state, fileurl, None, 1 as ::core::ffi::c_int)
            == 0
        {
            let mut s: *mut ::core::ffi::c_char = _estrndup(
                new_state.cwd,
                new_state.cwd_length,
            );
            tmp = xdebug_sprintf(
                b"file://%s\0" as *const u8 as *const ::core::ffi::c_char,
                s,
            );
            _efree(s as *mut ::core::ffi::c_void);
        }
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
    } else if *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        || *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
    {
        tmp = xdebug_sprintf(
            b"file:%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else if *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32
        || *fileurl.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32
    {
        tmp = xdebug_sprintf(
            b"file://%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else if *fileurl.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == ':' as i32
    {
        tmp = xdebug_sprintf(
            b"file:///%s\0" as *const u8 as *const ::core::ffi::c_char,
            encoded_fileurl,
        );
    } else {
        tmp = strdup(encoded_fileurl);
    }
    l = strlen(tmp) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < l {
        if *tmp.offset(i as isize) as ::core::ffi::c_int == '\\' as i32 {
            *tmp.offset(i as isize) = '/' as i32 as ::core::ffi::c_char;
        }
        i += 1;
    }
    free(encoded_fileurl as *mut ::core::ffi::c_void);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_zstr_path_to_url(
    mut string: *mut zend_string,
) -> *mut ::core::ffi::c_char {
    return xdebug_path_to_url(
        &raw mut (*string).val as *mut ::core::ffi::c_char,
        (*string).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_xdebug_str_path_to_url(
    mut string: *mut xdebug_str,
) -> *mut ::core::ffi::c_char {
    return xdebug_path_to_url((*string).d, (*string).l);
}
unsafe extern "C" fn xdebug_open_file(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            extension,
        );
    } else {
        tmp_fname = strdup(fname);
    }
    fh = fopen(tmp_fname, mode) as *mut FILE;
    if php_zend_type_core::ptr_is_present(fh.is_null()) && php_zend_type_core::ptr_is_present(new_fname.is_null()) {
        *new_fname = tmp_fname;
    } else {
        free(tmp_fname as *mut ::core::ffi::c_void);
    }
    return fh;
}
unsafe extern "C" fn xdebug_open_file_with_random_ext(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%06x.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            (1000000 as ::core::ffi::c_int as ::core::ffi::c_double * php_combined_lcg())
                as ::core::ffi::c_long,
            extension,
        );
    } else {
        tmp_fname = xdebug_sprintf(
            b"%s.%06x\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            (1000000 as ::core::ffi::c_int as ::core::ffi::c_double * php_combined_lcg())
                as ::core::ffi::c_long,
            extension,
        );
    }
    fh = fopen(tmp_fname, mode) as *mut FILE;
    if php_zend_type_core::ptr_is_present(fh.is_null()) && php_zend_type_core::ptr_is_present(new_fname.is_null()) {
        *new_fname = tmp_fname;
    } else {
        free(tmp_fname as *mut ::core::ffi::c_void);
    }
    return fh;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_fopen(
    mut fname: *mut ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut extension: *const ::core::ffi::c_char,
    mut new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut current_block: u64;
    let mut r: ::core::ffi::c_int = 0;
    let mut fh: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: stat = stat {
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
    };
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'a' as i32
        || *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'r' as i32
    {
        return xdebug_open_file(fname, mode, extension, new_fname);
    }
    filename_len = (filename_len as size_t)
        .wrapping_add(if php_zend_type_core::ptr_is_present(fname.is_null()) { strlen(fname) } else { 0 as size_t })
        as ::core::ffi::c_int as ::core::ffi::c_int;
    filename_len = (filename_len as size_t)
        .wrapping_add(
            (if php_zend_type_core::ptr_is_present(extension.is_null()) { strlen(extension) } else { 0 as size_t })
                .wrapping_add(1 as size_t),
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
    filename_len += 8 as ::core::ffi::c_int;
    if filename_len > NAME_MAX {
        *fname
            .offset(
                (NAME_MAX as size_t)
                    .wrapping_sub(
                        (if php_zend_type_core::ptr_is_present(extension.is_null()) {
                            strlen(extension)
                        } else {
                            0 as size_t
                        }),
                    ) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(extension.is_null()) {
        tmp_fname = xdebug_sprintf(
            b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            extension,
        );
    } else {
        tmp_fname = strdup(fname);
    }
    r = lstat(tmp_fname, &raw mut buf);
    if r == -(1 as ::core::ffi::c_int) {
        fh = xdebug_open_file(
            fname,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
    } else if buf.st_mode & __S_IFMT as __mode_t == 0o120000 as __mode_t {
        fh = xdebug_open_file_with_random_ext(
            fname,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
    } else {
        fh = xdebug_open_file(
            fname,
            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
            extension,
            new_fname,
        );
        if php_zend_type_core::ptr_is_absent(fh.is_null()) {
            fh = xdebug_open_file_with_random_ext(
                fname,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                extension,
                new_fname,
            );
        } else {
            r = flock(fileno(fh), LOCK_EX | LOCK_NB);
            if r == -(1 as ::core::ffi::c_int) {
                if *__errno_location() == EWOULDBLOCK {
                    fclose(fh);
                    fh = xdebug_open_file_with_random_ext(
                        fname,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        extension,
                        new_fname,
                    );
                    current_block = 3145468230166146157;
                } else {
                    current_block = 10652014663920648156;
                }
            } else {
                current_block = 10652014663920648156;
            }
            match current_block {
                3145468230166146157 => {}
                _ => {
                    fh = freopen(
                        tmp_fname,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        fh,
                    );
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(fh.is_null()) {
        flock(fileno(fh), LOCK_EX | LOCK_NB);
    }
    free(tmp_fname as *mut ::core::ffi::c_void);
    return fh;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_output_filename(
    mut filename: *mut *mut ::core::ffi::c_char,
    mut format: *mut ::core::ffi::c_char,
    mut script_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            let mut current_block_49: u64;
            match *format as ::core::ffi::c_int {
                99 => {
                    if !getcwd(
                            &raw mut cwd as *mut ::core::ffi::c_char,
                            (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as size_t,
                        )
                        .is_null()
                    {
                        xdebug_str_add_fmt(
                            &raw mut fname,
                            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                            xdebug_crc32(
                                &raw mut cwd as *mut ::core::ffi::c_char,
                                strlen(&raw mut cwd as *mut ::core::ffi::c_char)
                                    as ::core::ffi::c_int,
                            ),
                        );
                    }
                    current_block_49 = 7343950298149844727;
                }
                112 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        xdebug_get_pid(),
                    );
                    current_block_49 = 7343950298149844727;
                }
                114 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%06x\0" as *const u8 as *const ::core::ffi::c_char,
                        (1000000 as ::core::ffi::c_int as ::core::ffi::c_double
                            * php_combined_lcg()) as ::core::ffi::c_long,
                    );
                    current_block_49 = 7343950298149844727;
                }
                115 => {
                    let mut char_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut script_name_tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    if php_zend_type_core::ptr_is_absent(script_name.is_null()) {
                        current_block_49 = 7343950298149844727;
                    } else {
                        script_name_tmp = strdup(script_name);
                        loop {
                            char_ptr = strpbrk(
                                script_name_tmp,
                                b"/\\: \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            if php_zend_type_core::ptr_is_absent(char_ptr.is_null()) {
                                break;
                            }
                            *char_ptr.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        char_ptr = strrchr(script_name_tmp, '.' as i32);
                        if php_zend_type_core::ptr_is_present(char_ptr.is_null()) {
                            *char_ptr.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        xdebug_str_add(
                            &raw mut fname,
                            script_name_tmp,
                            0 as ::core::ffi::c_int,
                        );
                        free(script_name_tmp as *mut ::core::ffi::c_void);
                        current_block_49 = 7343950298149844727;
                    }
                }
                116 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        xdebug_get_nanotime().wrapping_div(NANOS_IN_SEC as uint64_t),
                    );
                    current_block_49 = 7343950298149844727;
                }
                117 => {
                    let mut nanotime: uint64_t = xdebug_get_nanotime();
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%lu.%06d\0" as *const u8 as *const ::core::ffi::c_char,
                        nanotime.wrapping_div(NANOS_IN_SEC as uint64_t),
                        nanotime
                            .wrapping_rem(NANOS_IN_SEC as uint64_t)
                            .wrapping_div(NANOS_IN_MICROSEC as uint64_t),
                    );
                    current_block_49 = 7343950298149844727;
                }
                72 => {
                    current_block_49 = 3963821311573970952;
                }
                85 | 82 => {
                    current_block_49 = 3963821311573970952;
                }
                83 => {
                    let mut data_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut char_ptr_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut strval_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut sess_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    sess_name = zend_ini_string(
                        b"session.name\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t,
                        0 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_present(sess_name.is_null())
                        && zval_get_type(
                            (&raw mut core_globals.http_globals as *mut zval)
                                .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
                        ) as ::core::ffi::c_int == IS_ARRAY
                        && {
                            data_0 = zend_hash_str_find(
                                core_globals
                                    .http_globals[2 as ::core::ffi::c_int as usize]
                                    .value
                                    .arr,
                                sess_name,
                                strlen(sess_name),
                            ) as *mut zval;
                            php_zend_type_core::ptr_is_present(data_0.is_null())
                        } && (*(*data_0).value.str_0).len < 100 as size_t
                    {
                        strval_0 = _estrdup(
                            &raw mut (*(*data_0).value.str_0).val
                                as *mut ::core::ffi::c_char,
                        );
                        loop {
                            char_ptr_1 = strpbrk(
                                strval_0,
                                b"/\\.?&+ \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            if php_zend_type_core::ptr_is_absent(char_ptr_1.is_null()) {
                                break;
                            }
                            *char_ptr_1.offset(0 as ::core::ffi::c_int as isize) = '_'
                                as i32 as ::core::ffi::c_char;
                        }
                        xdebug_str_add(
                            &raw mut fname,
                            strval_0,
                            0 as ::core::ffi::c_int,
                        );
                        _efree(strval_0 as *mut ::core::ffi::c_void);
                    }
                    current_block_49 = 7343950298149844727;
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    current_block_49 = 7343950298149844727;
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                    current_block_49 = 7343950298149844727;
                }
                _ => {
                    current_block_49 = 7343950298149844727;
                }
            }
            match current_block_49 {
                3963821311573970952 => {
                    let mut char_ptr_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut strval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                    if zval_get_type(
                        (&raw mut core_globals.http_globals as *mut zval)
                            .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
                    ) as ::core::ffi::c_int == IS_ARRAY
                    {
                        match *format as ::core::ffi::c_int {
                            72 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"HTTP_HOST\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            82 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"REQUEST_URI\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            85 => {
                                data = zend_hash_str_find(
                                    core_globals
                                        .http_globals[3 as ::core::ffi::c_int as usize]
                                        .value
                                        .arr,
                                    b"UNIQUE_ID\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) as *mut zval;
                            }
                            _ => {}
                        }
                        if php_zend_type_core::ptr_is_present(data.is_null()) {
                            strval = _estrdup(
                                &raw mut (*(*data).value.str_0).val
                                    as *mut ::core::ffi::c_char,
                            );
                            loop {
                                char_ptr_0 = strpbrk(
                                    strval,
                                    b"/\\.?&+:*\"<>| \0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                if php_zend_type_core::ptr_is_absent(char_ptr_0.is_null()) {
                                    break;
                                }
                                *char_ptr_0.offset(0 as ::core::ffi::c_int as isize) = '_'
                                    as i32 as ::core::ffi::c_char;
                            }
                            xdebug_str_add(
                                &raw mut fname,
                                strval,
                                0 as ::core::ffi::c_int,
                            );
                            _efree(strval as *mut ::core::ffi::c_void);
                        }
                    }
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    *filename = fname.d;
    return fname.l as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_file_link(
    mut filename: *mut *mut ::core::ffi::c_char,
    mut error_filename: *const ::core::ffi::c_char,
    mut error_lineno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut format: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .file_link_format;
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            match *format as ::core::ffi::c_int {
                102 => {
                    xdebug_str_add(
                        &raw mut fname,
                        error_filename,
                        0 as ::core::ffi::c_int,
                    );
                }
                108 => {
                    xdebug_str_add_fmt(
                        &raw mut fname,
                        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                        error_lineno,
                    );
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    *filename = fname.d;
    return fname.l as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_format_filename(
    mut formatted_name: *mut *mut ::core::ffi::c_char,
    mut default_fmt: *const ::core::ffi::c_char,
    mut filename: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut fname: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut parent: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut ancester: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut full_filename: *const ::core::ffi::c_char = &raw mut (*filename).val
        as *mut ::core::ffi::c_char;
    let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
    let mut slash: *mut ::core::ffi::c_char = xdebug_sprintf(
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        DEFAULT_SLASH,
    );
    let mut fmt: *mut ::core::ffi::c_char = xdebug_globals
        .settings
        .library
        .filename_format;
    let mut format: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_present(fmt.is_null())
        && php_zend_type_core::value_is_nonzero(*fmt.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        fmt as *const ::core::ffi::c_char
    } else {
        default_fmt
    };
    parts = xdebug_arg_ctor();
    xdebug_explode(slash, full_filename, parts, -(1 as ::core::ffi::c_int));
    name = *(*parts).args.offset(((*parts).c - 1 as ::core::ffi::c_int) as isize);
    parent = if (*parts).c > 1 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            (*parts).c - 2 as ::core::ffi::c_int,
            (*parts).c - 1 as ::core::ffi::c_int,
        )
    } else {
        xdebug_str_create_from_char(name)
    };
    ancester = if (*parts).c > 2 as ::core::ffi::c_int {
        xdebug_join(
            slash,
            parts,
            (*parts).c - 3 as ::core::ffi::c_int,
            (*parts).c - 1 as ::core::ffi::c_int,
        )
    } else {
        xdebug_str_copy(parent)
    };
    while *format != 0 {
        if *format as ::core::ffi::c_int != '%' as i32 {
            xdebug_str_addc(&raw mut fname, *format);
        } else {
            format = format.offset(1);
            match *format as ::core::ffi::c_int {
                110 => {
                    xdebug_str_add(&raw mut fname, name, 0 as ::core::ffi::c_int);
                }
                112 => {
                    xdebug_str_add_str(&raw mut fname, parent);
                }
                97 => {
                    xdebug_str_add_str(&raw mut fname, ancester);
                }
                102 => {
                    xdebug_str_add(
                        &raw mut fname,
                        full_filename,
                        0 as ::core::ffi::c_int,
                    );
                }
                115 => {
                    xdebug_str_addc(
                        &raw mut fname,
                        DEFAULT_SLASH as ::core::ffi::c_char,
                    );
                }
                37 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                }
                0 => {
                    xdebug_str_addc(&raw mut fname, '%' as i32 as ::core::ffi::c_char);
                    format = format.offset(-1);
                }
                _ => {}
            }
        }
        format = format.offset(1);
    }
    free(slash as *mut ::core::ffi::c_void);
    xdebug_str_free(ancester);
    xdebug_str_free(parent);
    xdebug_arg_dtor(parts);
    *formatted_name = fname.d;
    return fname.l as ::core::ffi::c_int;
}
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const NAME_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
