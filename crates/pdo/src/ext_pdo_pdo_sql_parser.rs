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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn pdo_raise_impl_error(
        dbh: *mut pdo_dbh_t,
        stmt: *mut pdo_stmt_t,
        sqlstate: *mut ::core::ffi::c_char,
        supp: *const ::core::ffi::c_char,
    );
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
pub type ssize_t = isize;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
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
pub type ptrdiff_t = isize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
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
pub type zend_function_entry = _zend_function_entry;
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

impl _php_stream {
    pub fn is_persistent(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as uint16_t
    }
    pub fn set_is_persistent(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as uint16_t
    }
    pub fn set_in_free(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value as u16 & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as uint16_t
    }
    pub fn set_eof(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value as u16 & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as uint16_t
    }
    pub fn set___exposed(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as uint16_t
    }
    pub fn set_fclose_stdiocast(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value as u16 & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as uint16_t
    }
    pub fn set_has_buffered_data(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value as u16 & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as uint16_t
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value as u16 & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> uint16_t {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as uint16_t
    }
    pub fn set_fatal_error(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value as u16 & 1) << 9);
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
pub struct _pdo_dbh_t {
    pub methods: *const pdo_dbh_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub username: *mut ::core::ffi::c_char,
    pub password: *mut ::core::ffi::c_char,
                            pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: uint8_t,
    pub error_mode: uint8_t,
    pub oracle_nulls: uint8_t,
    pub native_case: uint8_t,
    pub desired_case: uint8_t,
    pub max_escaped_char_length: uint8_t,
    pub data_source: *const ::core::ffi::c_char,
    pub data_source_len: size_t,
    pub error_code: pdo_error_type,
    pub default_fetch_type: uint16_t,
    pub persistent_id: *const ::core::ffi::c_char,
    pub persistent_id_len: size_t,
    pub refcount: uint32_t,
    pub cls_methods: [*mut HashTable; 2],
    pub driver: *mut pdo_driver_t,
    pub def_stmt_ce: *mut zend_class_entry,
    pub def_stmt_ctor_args: zval,
    pub query_stmt: *mut pdo_stmt_t,
    pub query_stmt_obj: *mut zend_object,
}

impl _pdo_dbh_t {
    pub fn is_persistent(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 0) & 1) != 0
    }
    pub fn set_is_persistent(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 0)) | ((value as u8 & 1) << 0);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn auto_commit(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 1) & 1) != 0
    }
    pub fn set_auto_commit(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 1)) | ((value as u8 & 1) << 1);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn is_closed(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 2) & 1) != 0
    }
    pub fn set_is_closed(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 2)) | ((value as u8 & 1) << 2);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn alloc_own_columns(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 3) & 1) != 0
    }
    pub fn set_alloc_own_columns(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 3)) | ((value as u8 & 1) << 3);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn in_txn(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 4) & 1) != 0
    }
    pub fn set_in_txn(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 4)) | ((value as u8 & 1) << 4);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn stringify(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 5) & 1) != 0
    }
    pub fn set_stringify(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 5)) | ((value as u8 & 1) << 5);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
}
pub type pdo_stmt_t = _pdo_stmt_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_stmt_t {
    pub methods: *const pdo_stmt_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub error_code: pdo_error_type,
                            pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut HashTable,
    pub bound_param_map: *mut HashTable,
    pub bound_columns: *mut HashTable,
    pub columns: *mut pdo_column_data,
    pub column_count: int32_t,
    pub default_fetch_type: pdo_fetch_type,
    pub fetch: C2RustUnnamed_16,
    pub lazy_object_ref: *mut zend_object,
    pub dbh: *mut pdo_dbh_t,
    pub database_object_handle: *mut zend_object,
    pub row_count: zend_long,
    pub query_string: *mut zend_string,
    pub active_query_string: *mut zend_string,
    pub named_rewrite_template: *const ::core::ffi::c_char,
    pub std: zend_object,
}

impl _pdo_stmt_t {
    pub fn executed(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 0) & 1) as uint16_t
    }
    pub fn set_executed(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_fetch(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 1) & 1) as uint16_t
    }
    pub fn set_in_fetch(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 1)) | ((value as u16 & 1) << 1);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn supports_placeholders(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 2) & 3) as uint16_t
    }
    pub fn set_supports_placeholders(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(3 << 2)) | ((value as u16 & 3) << 2);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_param_event(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 4) & 1) as uint16_t
    }
    pub fn set_in_param_event(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn execute_incomplete(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 5) & 1) as uint16_t
    }
    pub fn set_execute_incomplete(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 5)) | ((value as u16 & 1) << 5);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn reserved(&self) -> uint16_t {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 6) & 1023) as uint16_t
    }
    pub fn set_reserved(&mut self, value: uint16_t) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1023 << 6)) | ((value as u16 & 1023) << 6);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
}
pub type pdo_dbh_t = _pdo_dbh_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub column: ::core::ffi::c_int,
    pub cls: C2RustUnnamed_18,
    pub func: C2RustUnnamed_17,
    pub into: *mut zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub fcc: zend_fcall_info_cache,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub ctor_args: *mut HashTable,
    pub ce: *mut zend_class_entry,
}
pub type pdo_fetch_type = ::core::ffi::c_uint;
pub const PDO_FETCH_KEY_PAIR: pdo_fetch_type = 12;
pub const PDO_FETCH_NAMED: pdo_fetch_type = 11;
pub const PDO_FETCH_FUNC: pdo_fetch_type = 10;
pub const PDO_FETCH_INTO: pdo_fetch_type = 9;
pub const PDO_FETCH_CLASS: pdo_fetch_type = 8;
pub const PDO_FETCH_COLUMN: pdo_fetch_type = 7;
pub const PDO_FETCH_BOUND: pdo_fetch_type = 6;
pub const PDO_FETCH_OBJ: pdo_fetch_type = 5;
pub const PDO_FETCH_BOTH: pdo_fetch_type = 4;
pub const PDO_FETCH_NUM: pdo_fetch_type = 3;
pub const PDO_FETCH_ASSOC: pdo_fetch_type = 2;
pub const PDO_FETCH_LAZY: pdo_fetch_type = 1;
pub const PDO_FETCH_USE_DEFAULT: pdo_fetch_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_column_data {
    pub name: *mut zend_string,
    pub maxlen: size_t,
    pub precision: zend_ulong,
}
pub type pdo_error_type = [::core::ffi::c_char; 6];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_stmt_methods {
    pub dtor: pdo_stmt_dtor_func,
    pub executer: pdo_stmt_execute_func,
    pub fetcher: pdo_stmt_fetch_func,
    pub describer: pdo_stmt_describe_col_func,
    pub get_col: pdo_stmt_get_col_data_func,
    pub param_hook: pdo_stmt_param_hook_func,
    pub set_attribute: pdo_stmt_set_attr_func,
    pub get_attribute: pdo_stmt_get_attr_func,
    pub get_column_meta: pdo_stmt_get_column_meta_func,
    pub next_rowset: pdo_stmt_next_rowset_func,
    pub cursor_closer: pdo_stmt_cursor_closer_func,
}
pub type pdo_stmt_cursor_closer_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_next_rowset_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_get_column_meta_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_stmt_get_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_stmt_set_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_stmt_param_hook_func = Option<
    unsafe extern "C" fn(
        *mut pdo_stmt_t,
        *mut pdo_bound_param_data,
        pdo_param_event,
    ) -> ::core::ffi::c_int,
>;
pub type pdo_param_event = ::core::ffi::c_uint;
pub const PDO_PARAM_EVT_NORMALIZE: pdo_param_event = 6;
pub const PDO_PARAM_EVT_FETCH_POST: pdo_param_event = 5;
pub const PDO_PARAM_EVT_FETCH_PRE: pdo_param_event = 4;
pub const PDO_PARAM_EVT_EXEC_POST: pdo_param_event = 3;
pub const PDO_PARAM_EVT_EXEC_PRE: pdo_param_event = 2;
pub const PDO_PARAM_EVT_FREE: pdo_param_event = 1;
pub const PDO_PARAM_EVT_ALLOC: pdo_param_event = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_bound_param_data {
    pub parameter: zval,
    pub driver_params: zval,
    pub paramno: zend_long,
    pub name: *mut zend_string,
    pub max_value_len: zend_long,
    pub driver_data: *mut ::core::ffi::c_void,
    pub stmt: *mut pdo_stmt_t,
    pub param_type: pdo_param_type,
    pub is_param: ::core::ffi::c_int,
}
pub type pdo_param_type = ::core::ffi::c_uint;
pub const PDO_PARAM_STR_CHAR: pdo_param_type = 536870912;
pub const PDO_PARAM_STR_NATL: pdo_param_type = 1073741824;
pub const PDO_PARAM_INPUT_OUTPUT: pdo_param_type = 2147483648;
pub const PDO_PARAM_STMT: pdo_param_type = 4;
pub const PDO_PARAM_LOB: pdo_param_type = 3;
pub const PDO_PARAM_STR: pdo_param_type = 2;
pub const PDO_PARAM_INT: pdo_param_type = 1;
pub const PDO_PARAM_BOOL: pdo_param_type = 5;
pub const PDO_PARAM_NULL: pdo_param_type = 0;
pub type pdo_stmt_get_col_data_func = Option<
    unsafe extern "C" fn(
        *mut pdo_stmt_t,
        ::core::ffi::c_int,
        *mut zval,
        *mut pdo_param_type,
    ) -> ::core::ffi::c_int,
>;
pub type pdo_stmt_describe_col_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t, ::core::ffi::c_int) -> ::core::ffi::c_int>;
pub type pdo_stmt_fetch_func = Option<
    unsafe extern "C" fn(*mut pdo_stmt_t, pdo_fetch_orientation, zend_long) -> ::core::ffi::c_int,
>;
pub type pdo_fetch_orientation = ::core::ffi::c_uint;
pub const PDO_FETCH_ORI_REL: pdo_fetch_orientation = 5;
pub const PDO_FETCH_ORI_ABS: pdo_fetch_orientation = 4;
pub const PDO_FETCH_ORI_LAST: pdo_fetch_orientation = 3;
pub const PDO_FETCH_ORI_FIRST: pdo_fetch_orientation = 2;
pub const PDO_FETCH_ORI_PRIOR: pdo_fetch_orientation = 1;
pub const PDO_FETCH_ORI_NEXT: pdo_fetch_orientation = 0;
pub type pdo_stmt_execute_func =
    Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
pub type pdo_stmt_dtor_func = Option<unsafe extern "C" fn(*mut pdo_stmt_t) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_driver_t {
    pub driver_name: *const ::core::ffi::c_char,
    pub driver_name_len: size_t,
    pub api_version: zend_ulong,
    pub db_handle_factory:
        Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut zval) -> ::core::ffi::c_int>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pdo_dbh_methods {
    pub closer: pdo_dbh_close_func,
    pub preparer: pdo_dbh_prepare_func,
    pub doer: pdo_dbh_do_func,
    pub quoter: pdo_dbh_quote_func,
    pub begin: pdo_dbh_txn_func,
    pub commit: pdo_dbh_txn_func,
    pub rollback: pdo_dbh_txn_func,
    pub set_attribute: pdo_dbh_set_attr_func,
    pub last_id: pdo_dbh_last_id_func,
    pub fetch_err: pdo_dbh_fetch_error_func,
    pub get_attribute: pdo_dbh_get_attr_func,
    pub check_liveness: pdo_dbh_check_liveness_func,
    pub get_driver_methods: pdo_dbh_get_driver_methods_func,
    pub persistent_shutdown: pdo_dbh_request_shutdown,
    pub in_transaction: pdo_dbh_txn_func,
    pub get_gc: pdo_dbh_get_gc_func,
    pub scanner: pdo_dbh_sql_scanner,
}
pub type pdo_dbh_sql_scanner =
    Option<unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int>;
pub type pdo_scanner_t = _pdo_scanner_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_scanner_t {
    pub ptr: *const ::core::ffi::c_char,
    pub cur: *const ::core::ffi::c_char,
    pub tok: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
pub type pdo_dbh_get_gc_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_get_gc_buffer) -> ()>;
pub type pdo_dbh_txn_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> bool>;
pub type pdo_dbh_request_shutdown = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> ()>;
pub type pdo_dbh_get_driver_methods_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, ::core::ffi::c_int) -> *const zend_function_entry>;
pub type pdo_dbh_check_liveness_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> zend_result>;
pub type pdo_dbh_get_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> ::core::ffi::c_int>;
pub type pdo_dbh_fetch_error_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *mut pdo_stmt_t, *mut zval) -> ()>;
pub type pdo_dbh_last_id_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> *mut zend_string>;
pub type pdo_dbh_set_attr_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, zend_long, *mut zval) -> bool>;
pub type pdo_dbh_quote_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string, pdo_param_type) -> *mut zend_string,
>;
pub type pdo_dbh_do_func =
    Option<unsafe extern "C" fn(*mut pdo_dbh_t, *const zend_string) -> zend_long>;
pub type pdo_dbh_prepare_func = Option<
    unsafe extern "C" fn(*mut pdo_dbh_t, *mut zend_string, *mut pdo_stmt_t, *mut zval) -> bool,
>;
pub type pdo_dbh_close_func = Option<unsafe extern "C" fn(*mut pdo_dbh_t) -> ()>;
pub type pdo_placeholder_support = ::core::ffi::c_uint;
pub const PDO_PLACEHOLDER_POSITIONAL: pdo_placeholder_support = 2;
pub const PDO_PLACEHOLDER_NAMED: pdo_placeholder_support = 1;
pub const PDO_PLACEHOLDER_NONE: pdo_placeholder_support = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct placeholder {
    pub pos: *const ::core::ffi::c_char,
    pub len: size_t,
    pub quoted: *mut zend_string,
    pub bindno: ::core::ffi::c_int,
    pub next: *mut placeholder,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct custom_quote {
    pub pos: *const ::core::ffi::c_char,
    pub len: size_t,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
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
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string =
            zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op);
    };
}
unsafe extern "C" fn default_scanner(mut s: *mut pdo_scanner_t) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut cursor: *const ::core::ffi::c_char = (*s).cur;
    (*s).tok = cursor;
    let mut yych: ::core::ffi::c_uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if ((*s).end.offset_from(cursor) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
            (*s).cur = cursor;
            return 6 as ::core::ffi::c_int;
        }
    }
    yych = *cursor as ::core::ffi::c_uchar;
    match yych as ::core::ffi::c_int {
        0 => {
            current_block = 17299205508747640789;
        }
        34 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if yych as ::core::ffi::c_int >= 0x1 as ::core::ffi::c_int {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 17299205508747640789;
                            break;
                        }
                        34 => {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            cursor = cursor.offset(1);
                            (*s).ptr = cursor;
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                34 => {}
                                _ => {
                                    current_block = 3484069501471318926;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            } else {
                current_block = 13951383797199049093;
            }
        }
        39 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 13951383797199049093;
            } else {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 17299205508747640789;
                            break;
                        }
                        39 => {
                            yyaccept = 2 as ::core::ffi::c_uint;
                            cursor = cursor.offset(1);
                            (*s).ptr = cursor;
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                39 => {}
                                _ => {
                                    current_block = 4055569296649838679;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            }
        }
        45 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                45 => {
                    loop {
                        cursor = cursor.offset(1);
                        if (*s).end <= cursor {
                            if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                (*s).cur = cursor;
                                return 6 as ::core::ffi::c_int;
                            }
                        }
                        yych = *cursor as ::core::ffi::c_uchar;
                        match yych as ::core::ffi::c_int {
                            10 => {
                                break;
                            }
                            _ => {}
                        }
                    }
                    current_block = 11588474710908536870;
                }
                _ => {
                    current_block = 13951383797199049093;
                }
            }
        }
        47 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                42 => {
                    '_yy22: loop {
                        cursor = cursor.offset(1);
                        if (*s).end <= cursor {
                            if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                (*s).cur = cursor;
                                return 6 as ::core::ffi::c_int;
                            }
                        }
                        yych = *cursor as ::core::ffi::c_uchar;
                        match yych as ::core::ffi::c_int {
                            42 => {}
                            _ => {
                                continue;
                            }
                        }
                        loop {
                            cursor = cursor.offset(1);
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                42 => {}
                                47 => {
                                    break '_yy22;
                                }
                                _ => {
                                    break;
                                }
                            }
                        }
                    }
                    cursor = cursor.offset(1);
                    current_block = 11588474710908536870;
                }
                _ => {
                    current_block = 13951383797199049093;
                }
            }
        }
        58 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66 | 67 | 68 | 69 | 70
                | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86
                | 87 | 88 | 89 | 90 | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118
                | 119 | 120 | 121 | 122 => {
                    current_block = 15641325344105311757;
                    loop {
                        match current_block {
                            15641325344105311757 => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66
                                    | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78
                                    | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                                    | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                                    | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115
                                    | 116 | 117 | 118 | 119 | 120 | 121 | 122 => {
                                        current_block = 15641325344105311757;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 2 as ::core::ffi::c_int;
                            }
                            _ => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    58 => {
                                        current_block = 11695885053660333125;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 17806924613028604117;
                }
                58 => {
                    current_block = 11695885053660333125;
                    loop {
                        match current_block {
                            15641325344105311757 => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66
                                    | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78
                                    | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                                    | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                                    | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115
                                    | 116 | 117 | 118 | 119 | 120 | 121 | 122 => {
                                        current_block = 15641325344105311757;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 2 as ::core::ffi::c_int;
                            }
                            _ => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    58 => {
                                        current_block = 11695885053660333125;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 17806924613028604117;
                }
                _ => {
                    current_block = 13951383797199049093;
                }
            }
        }
        63 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                63 => loop {
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                    match yych as ::core::ffi::c_int {
                        63 => {}
                        _ => {
                            break;
                        }
                    }
                },
                _ => {
                    (*s).cur = cursor;
                    return 3 as ::core::ffi::c_int;
                }
            }
            current_block = 17806924613028604117;
        }
        _ => {
            loop {
                cursor = cursor.offset(1);
                if (*s).end <= cursor {
                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                        (*s).cur = cursor;
                        return 6 as ::core::ffi::c_int;
                    }
                }
                yych = *cursor as ::core::ffi::c_uchar;
                match yych as ::core::ffi::c_int {
                    0 | 34 | 39 | 45 | 47 | 58 | 63 => {
                        break;
                    }
                    _ => {}
                }
            }
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
    }
    match current_block {
        17299205508747640789 => {
            cursor = (*s).ptr;
            match yyaccept {
                0 => {
                    current_block = 13951383797199049093;
                }
                1 => {
                    current_block = 3484069501471318926;
                }
                _ => {
                    current_block = 4055569296649838679;
                }
            }
        }
        17806924613028604117 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        11588474710908536870 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    match current_block {
        3484069501471318926 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        4055569296649838679 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {
            (*s).cur = (*s).tok.offset(1 as ::core::ffi::c_int as isize);
            return 1 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn free_param_name(mut el: *mut zval) {
    zend_string_release((*el).value.ptr as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_parse_params(
    mut stmt: *mut pdo_stmt_t,
    mut inquery: *mut zend_string,
    mut outquery: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut s: pdo_scanner_t = _pdo_scanner_t {
        ptr: ::core::ptr::null::<::core::ffi::c_char>(),
        cur: ::core::ptr::null::<::core::ffi::c_char>(),
        tok: ::core::ptr::null::<::core::ffi::c_char>(),
        end: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut newbuffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut t: ptrdiff_t = 0;
    let mut bindno: uint32_t = 0 as uint32_t;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut escapes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut newbuffer_len: size_t = 0;
    let mut params: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut param: *mut pdo_bound_param_data = ::core::ptr::null_mut::<pdo_bound_param_data>();
    let mut query_type: ::core::ffi::c_int = PDO_PLACEHOLDER_NONE as ::core::ffi::c_int;
    let mut placeholders: *mut placeholder = ::core::ptr::null_mut::<placeholder>();
    let mut placetail: *mut placeholder = ::core::ptr::null_mut::<placeholder>();
    let mut plc: *mut placeholder = ::core::ptr::null_mut::<placeholder>();
    let mut scan: Option<unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int> = None;
    let mut custom_quote: custom_quote = custom_quote {
        pos: ::core::ptr::null::<::core::ffi::c_char>(),
        len: 0 as size_t,
    };
    scan = (if (*(*(*stmt).dbh).methods).scanner.is_some() {
        (*(*(*stmt).dbh).methods).scanner
            as Option<unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int>
    } else {
        Some(default_scanner as unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int)
    }) as Option<unsafe extern "C" fn(*mut pdo_scanner_t) -> ::core::ffi::c_int>;
    s.cur = &raw mut (*inquery).val as *mut ::core::ffi::c_char;
    s.end = s
        .cur
        .offset((*inquery).len as isize)
        .offset(1 as ::core::ffi::c_int as isize);
    loop {
        t = scan.expect("non-null function pointer")(&raw mut s) as ptrdiff_t;
        if !(t != PDO_PARSER_EOI as ptrdiff_t) {
            break;
        }
        if php_zend_type_core::ptr_is_present(custom_quote.pos.is_null()) {
            if t == PDO_PARSER_CUSTOM_QUOTE as ptrdiff_t
                && custom_quote.len == s.cur.offset_from(s.tok) as ::core::ffi::c_long as size_t
                && strncmp(s.tok, custom_quote.pos, custom_quote.len) == 0
            {
                custom_quote.pos = ::core::ptr::null::<::core::ffi::c_char>();
                custom_quote.len = 0 as size_t;
                continue;
            } else {
                if !(t == PDO_PARSER_ESCAPED_QUESTION as ptrdiff_t) {
                    continue;
                }
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Escaping question marks inside dollar quoted strings is not required anymore and is deprecated\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        } else if t == PDO_PARSER_CUSTOM_QUOTE as ptrdiff_t {
            custom_quote.pos = s.tok;
            custom_quote.len = s.cur.offset_from(s.tok) as ::core::ffi::c_long as size_t;
            continue;
        } else {
            if !(t == PDO_PARSER_BIND as ptrdiff_t
                || t == PDO_PARSER_BIND_POS as ptrdiff_t
                || t == PDO_PARSER_ESCAPED_QUESTION as ptrdiff_t)
            {
                continue;
            }
            if t == PDO_PARSER_ESCAPED_QUESTION as ptrdiff_t
                && (*stmt).supports_placeholders() as ::core::ffi::c_int
                    == PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int
            {
                continue;
            } else if t == PDO_PARSER_BIND as ptrdiff_t {
                let mut len: ptrdiff_t = s.cur.offset_from(s.tok) as ptrdiff_t;
                if (&raw mut (*inquery).val as *mut ::core::ffi::c_char)
                    < s.cur.offset(-(len as isize)) as *mut ::core::ffi::c_char
                    && *(*__ctype_b_loc())
                        .offset(*s.cur.offset((-len - 1 as ptrdiff_t) as isize)
                            as ::core::ffi::c_uchar
                            as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                {
                    continue;
                }
                query_type |= PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int;
            } else if t == PDO_PARSER_BIND_POS as ptrdiff_t {
                query_type |= PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int;
            }
        }
        plc = (if 0 != 0 {
            if ::core::mem::size_of::<placeholder>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<placeholder>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<placeholder>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<placeholder>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<placeholder>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<placeholder>() as size_t)
        }) as *mut placeholder;
        memset(
            plc as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<placeholder>() as size_t,
        );
        (*plc).next = ::core::ptr::null_mut::<placeholder>();
        (*plc).pos = s.tok;
        (*plc).len = s.cur.offset_from(s.tok) as ::core::ffi::c_long as size_t;
        if t == PDO_PARSER_ESCAPED_QUESTION as ptrdiff_t {
            (*plc).bindno = PDO_PARSER_BINDNO_ESCAPED_CHAR;
            (*plc).quoted = zend_one_char_string['?' as i32 as usize] as *mut zend_string;
            escapes += 1;
        } else {
            let fresh0 = bindno;
            bindno = bindno.wrapping_add(1);
            (*plc).bindno = fresh0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present(placetail.is_null()) {
            (*placetail).next = plc;
        } else {
            placeholders = plc;
        }
        placetail = plc;
    }
    if query_type
        == PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int
            | PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int
    {
        pdo_raise_impl_error(
            (*stmt).dbh,
            stmt,
            b"HY093\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"mixed named and positional parameters\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ret = -(1 as ::core::ffi::c_int);
    } else {
        params = (*stmt).bound_params;
        if (*stmt).supports_placeholders() as ::core::ffi::c_int
            == PDO_PLACEHOLDER_NONE as ::core::ffi::c_int
            && php_zend_type_core::ptr_is_present(params.is_null())
            && bindno != zend_hash_num_elements(params)
        {
            if query_type != PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int
                && bindno > zend_hash_num_elements(params)
            {
                let mut ok: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                plc = placeholders;
                while php_zend_type_core::ptr_is_present(plc.is_null()) {
                    param = zend_hash_str_find_ptr(params, (*plc).pos, (*plc).len)
                        as *mut pdo_bound_param_data;
                    if php_zend_type_core::ptr_is_absent(param.is_null()) {
                        ok = 0 as ::core::ffi::c_int;
                        break;
                    } else {
                        plc = (*plc).next;
                    }
                }
                if php_zend_type_core::value_is_nonzero(ok) {
                    current_block = 2308452881176934080;
                } else {
                    current_block = 7990025728955927862;
                }
            } else {
                current_block = 7990025728955927862;
            }
            match current_block {
                2308452881176934080 => {}
                _ => {
                    pdo_raise_impl_error(
                        (*stmt).dbh,
                        stmt,
                        b"HY093\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"number of bound variables does not match number of tokens\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    ret = -(1 as ::core::ffi::c_int);
                    current_block = 12166700658796258997;
                }
            }
        } else {
            if php_zend_type_core::ptr_is_absent(placeholders.is_null()) {
                return 0 as ::core::ffi::c_int;
            }
            if (*stmt).supports_placeholders() as ::core::ffi::c_int == query_type
                && php_zend_type_core::ptr_is_absent((*stmt).named_rewrite_template.is_null())
            {
                if php_zend_type_core::value_is_nonzero(escapes) {
                    newbuffer_len = (*inquery).len;
                    current_block = 5618949214173765771;
                } else {
                    ret = 0 as ::core::ffi::c_int;
                    current_block = 12166700658796258997;
                }
            } else {
                if query_type == PDO_PLACEHOLDER_NAMED as ::core::ffi::c_int
                    && php_zend_type_core::ptr_is_present((*stmt).named_rewrite_template.is_null())
                {
                    query_type = PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int;
                }
                current_block = 2308452881176934080;
            }
        }
        match current_block {
            12166700658796258997 => {}
            _ => {
                match current_block {
                    2308452881176934080 => {
                        if (*stmt).supports_placeholders() as ::core::ffi::c_int
                            == PDO_PLACEHOLDER_NONE as ::core::ffi::c_int
                        {
                            newbuffer_len = (*inquery).len;
                            plc = placeholders;
                            loop {
                                if !(php_zend_type_core::ptr_is_present(plc.is_null()) && php_zend_type_core::ptr_is_present(params.is_null())) {
                                    current_block = 5618949214173765771;
                                    break;
                                }
                                if !((*plc).bindno == PDO_PARSER_BINDNO_ESCAPED_CHAR) {
                                    if !(query_type == PDO_PLACEHOLDER_NONE as ::core::ffi::c_int) {
                                        if query_type
                                            == PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int
                                        {
                                            param = zend_hash_index_find_ptr(
                                                params,
                                                (*plc).bindno as zend_ulong,
                                            )
                                                as *mut pdo_bound_param_data;
                                        } else {
                                            param = zend_hash_str_find_ptr(
                                                params,
                                                (*plc).pos,
                                                (*plc).len,
                                            )
                                                as *mut pdo_bound_param_data;
                                        }
                                        if php_zend_type_core::ptr_is_absent(param.is_null()) {
                                            ret = -(1 as ::core::ffi::c_int);
                                            pdo_raise_impl_error(
                                                (*stmt).dbh,
                                                stmt,
                                                b"HY093\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                b"parameter was not defined\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            current_block = 12166700658796258997;
                                            break;
                                        } else {
                                            if (*(*(*stmt).dbh).methods).quoter.is_some() {
                                                let mut parameter: *mut zval =
                                                    ::core::ptr::null_mut::<zval>();
                                                if zval_get_type(&raw mut (*param).parameter)
                                                    as ::core::ffi::c_int
                                                    == IS_REFERENCE
                                                {
                                                    parameter =
                                                        &raw mut (*(*param).parameter.value.ref_0)
                                                            .val
                                                            as *mut zval;
                                                } else {
                                                    parameter = &raw mut (*param).parameter;
                                                }
                                                if (*param).param_type as ::core::ffi::c_uint
                                                    == PDO_PARAM_LOB as ::core::ffi::c_int
                                                        as ::core::ffi::c_uint
                                                    && zval_get_type(parameter)
                                                        as ::core::ffi::c_int
                                                        == IS_RESOURCE
                                                {
                                                    let mut stm: *mut php_stream =
                                                        ::core::ptr::null_mut::<php_stream>();
                                                    stm = zend_fetch_resource2_ex(
                                                        parameter,
                                                        b"stream\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        php_file_le_stream(),
                                                        php_file_le_pstream(),
                                                    )
                                                        as *mut php_stream;
                                                    if php_zend_type_core::ptr_is_present(stm.is_null()) {
                                                        let mut buf: *mut zend_string =
                                                            ::core::ptr::null_mut::<zend_string>();
                                                        buf = _php_stream_copy_to_mem(
                                                            stm,
                                                            -(1 as ::core::ffi::c_int) as size_t,
                                                            0 as ::core::ffi::c_int != 0,
                                                        );
                                                        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                                                            buf = zend_empty_string
                                                                as *mut zend_string;
                                                        }
                                                        (*plc).quoted = (*(*(*stmt).dbh).methods)
                                                            .quoter
                                                            .expect("non-null function pointer")(
                                                            (*stmt).dbh,
                                                            buf,
                                                            (*param).param_type,
                                                        );
                                                        if php_zend_type_core::ptr_is_present(buf.is_null()) {
                                                            zend_string_release_ex(
                                                                buf as *mut zend_string,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                        }
                                                        if php_zend_type_core::ptr_is_absent((*plc).quoted.is_null()) {
                                                            ret = -(1 as ::core::ffi::c_int);
                                                            strncpy(
                                                                &raw mut (*stmt).error_code
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut (*(*stmt).dbh).error_code
                                                                    as *mut ::core::ffi::c_char,
                                                                6 as size_t,
                                                            );
                                                            current_block = 12166700658796258997;
                                                            break;
                                                        }
                                                    } else {
                                                        pdo_raise_impl_error(
                                                            (*stmt).dbh,
                                                            stmt,
                                                            b"HY105\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char,
                                                            b"Expected a stream resource\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        ret = -(1 as ::core::ffi::c_int);
                                                        current_block = 12166700658796258997;
                                                        break;
                                                    }
                                                } else {
                                                    let mut param_type: pdo_param_type =
                                                        (*param).param_type;
                                                    let mut buf_0: *mut zend_string =
                                                        ::core::ptr::null_mut::<zend_string>();
                                                    if zval_get_type(parameter)
                                                        as ::core::ffi::c_int
                                                        == IS_NULL
                                                    {
                                                        param_type = PDO_PARAM_NULL;
                                                    }
                                                    match param_type as ::core::ffi::c_uint {
                                                        5 => {
                                                            (*plc).quoted =
                                                                (if zend_is_true(parameter)
                                                                    as ::core::ffi::c_int
                                                                    != 0
                                                                {
                                                                    zend_one_char_string
                                                                        ['1' as i32 as usize]
                                                                } else {
                                                                    zend_one_char_string
                                                                        ['0' as i32 as usize]
                                                                })
                                                                    as *mut zend_string;
                                                        }
                                                        1 => {
                                                            (*plc).quoted = zend_long_to_str(
                                                                zval_get_long(parameter),
                                                            );
                                                        }
                                                        0 => {
                                                            (*plc).quoted = *zend_known_strings
                                                                .offset(
                                                                    ZEND_STR_NULL
                                                                        as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut zend_string;
                                                        }
                                                        _ => {
                                                            buf_0 = zval_try_get_string(
                                                                parameter as *mut zval,
                                                            );
                                                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                                                            {
                                                                ret = -(1 as ::core::ffi::c_int);
                                                                strncpy(
                                                                    &raw mut (*stmt).error_code
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut (*(*stmt).dbh)
                                                                        .error_code
                                                                        as *mut ::core::ffi::c_char,
                                                                    6 as size_t,
                                                                );
                                                                current_block =
                                                                    12166700658796258997;
                                                                break;
                                                            } else {
                                                                (*plc).quoted = (*(*(*stmt).dbh)
                                                                    .methods)
                                                                    .quoter
                                                                    .expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    (*stmt).dbh,
                                                                    buf_0,
                                                                    param_type,
                                                                );
                                                                if php_zend_type_core::ptr_is_absent((*plc).quoted.is_null()) {
                                                                    ret =
                                                                        -(1 as ::core::ffi::c_int);
                                                                    strncpy(
                                                                        &raw mut (*stmt).error_code as *mut ::core::ffi::c_char,
                                                                        &raw mut (*(*stmt).dbh).error_code
                                                                            as *mut ::core::ffi::c_char,
                                                                        6 as size_t,
                                                                    );
                                                                    current_block =
                                                                        12166700658796258997;
                                                                    break;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if php_zend_type_core::ptr_is_present(buf_0.is_null()) {
                                                        zend_string_release_ex(
                                                            buf_0 as *mut zend_string,
                                                            0 as ::core::ffi::c_int != 0,
                                                        );
                                                    }
                                                }
                                            } else {
                                                let mut parameter_0: *mut zval =
                                                    ::core::ptr::null_mut::<zval>();
                                                if zval_get_type(&raw mut (*param).parameter)
                                                    as ::core::ffi::c_int
                                                    == IS_REFERENCE
                                                {
                                                    parameter_0 =
                                                        &raw mut (*(*param).parameter.value.ref_0)
                                                            .val
                                                            as *mut zval;
                                                } else {
                                                    parameter_0 = &raw mut (*param).parameter;
                                                }
                                                (*plc).quoted = zend_string_copy(
                                                    (*parameter_0).value.str_0 as *mut zend_string,
                                                )
                                                    as *mut zend_string;
                                            }
                                            newbuffer_len =
                                                newbuffer_len.wrapping_add((*(*plc).quoted).len);
                                        }
                                    }
                                }
                                plc = (*plc).next;
                            }
                        } else {
                            if query_type == PDO_PLACEHOLDER_POSITIONAL as ::core::ffi::c_int {
                                let mut tmpl: *const ::core::ffi::c_char =
                                    if php_zend_type_core::ptr_is_present((*stmt).named_rewrite_template.is_null()) {
                                        (*stmt).named_rewrite_template
                                    } else {
                                        b":pdo%d\0" as *const u8 as *const ::core::ffi::c_char
                                    };
                                let mut bind_no: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                                newbuffer_len = (*inquery).len;
                                if php_zend_type_core::ptr_is_absent((*stmt).bound_param_map.is_null()) {
                                    (*stmt).bound_param_map = (if 0 != 0 {
                                        if ::core::mem::size_of::<HashTable>() as usize
                                            <= 8 as usize
                                        {
                                            _emalloc_8()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 16 as usize
                                        {
                                            _emalloc_16()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 24 as usize
                                        {
                                            _emalloc_24()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 32 as usize
                                        {
                                            _emalloc_32()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 40 as usize
                                        {
                                            _emalloc_40()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 48 as usize
                                        {
                                            _emalloc_48()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 56 as usize
                                        {
                                            _emalloc_56()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 64 as usize
                                        {
                                            _emalloc_64()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 80 as usize
                                        {
                                            _emalloc_80()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 96 as usize
                                        {
                                            _emalloc_96()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 112 as usize
                                        {
                                            _emalloc_112()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 128 as usize
                                        {
                                            _emalloc_128()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 160 as usize
                                        {
                                            _emalloc_160()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 192 as usize
                                        {
                                            _emalloc_192()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 224 as usize
                                        {
                                            _emalloc_224()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 256 as usize
                                        {
                                            _emalloc_256()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 320 as usize
                                        {
                                            _emalloc_320()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 384 as usize
                                        {
                                            _emalloc_384()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 448 as usize
                                        {
                                            _emalloc_448()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 512 as usize
                                        {
                                            _emalloc_512()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 640 as usize
                                        {
                                            _emalloc_640()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 768 as usize
                                        {
                                            _emalloc_768()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 896 as usize
                                        {
                                            _emalloc_896()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1024 as usize
                                        {
                                            _emalloc_1024()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1280 as usize
                                        {
                                            _emalloc_1280()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1536 as usize
                                        {
                                            _emalloc_1536()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1792 as usize
                                        {
                                            _emalloc_1792()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2048 as usize
                                        {
                                            _emalloc_2048()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2560 as usize
                                        {
                                            _emalloc_2560()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 3072 as usize
                                        {
                                            _emalloc_3072()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= ZEND_MM_MAX_LARGE_SIZE
                                        {
                                            _emalloc_large(
                                                ::core::mem::size_of::<HashTable>() as size_t
                                            )
                                        } else {
                                            _emalloc_huge(
                                                ::core::mem::size_of::<HashTable>() as size_t
                                            )
                                        }
                                    } else {
                                        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                    })
                                        as *mut HashTable;
                                    _zend_hash_init(
                                        (*stmt).bound_param_map,
                                        13 as uint32_t,
                                        Some(
                                            free_param_name
                                                as unsafe extern "C" fn(*mut zval) -> (),
                                        ),
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                                plc = placeholders;
                                while php_zend_type_core::ptr_is_present(plc.is_null()) {
                                    let mut skip_map: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                    let mut p: *mut zend_string =
                                        ::core::ptr::null_mut::<zend_string>();
                                    let mut idxbuf: *mut zend_string =
                                        ::core::ptr::null_mut::<zend_string>();
                                    if !((*plc).bindno == PDO_PARSER_BINDNO_ESCAPED_CHAR) {
                                        let mut name: *mut zend_string = zend_string_init(
                                            (*plc).pos,
                                            (*plc).len,
                                            0 as ::core::ffi::c_int != 0,
                                        )
                                            as *mut zend_string;
                                        if zend_string_equals_cstr(
                                            name,
                                            b"?\0" as *const u8 as *const ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 2]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t),
                                        )
                                            as ::core::ffi::c_int
                                            != 0
                                            || {
                                                p = zend_hash_find_ptr(
                                                    (*stmt).bound_param_map,
                                                    name as *mut zend_string,
                                                )
                                                    as *mut zend_string;
                                                php_zend_type_core::ptr_is_absent(p.is_null())
                                            }
                                        {
                                            let fresh1 = bind_no;
                                            bind_no = bind_no + 1;
                                            idxbuf = zend_strpprintf(0 as size_t, tmpl, fresh1);
                                        } else {
                                            idxbuf = zend_string_copy(p as *mut zend_string)
                                                as *mut zend_string;
                                            skip_map = 1 as ::core::ffi::c_int;
                                        }
                                        (*plc).quoted = idxbuf;
                                        newbuffer_len =
                                            newbuffer_len.wrapping_add((*(*plc).quoted).len);
                                        if php_zend_type_core::value_is_zero(skip_map)
                                            && php_zend_type_core::ptr_is_present((*stmt).named_rewrite_template.is_null())
                                        {
                                            zend_hash_update_ptr(
                                                (*stmt).bound_param_map,
                                                name as *mut zend_string,
                                                zend_string_copy((*plc).quoted as *mut zend_string)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        zend_hash_index_update_ptr(
                                            (*stmt).bound_param_map,
                                            (*plc).bindno as zend_ulong,
                                            zend_string_copy((*plc).quoted as *mut zend_string)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        zend_string_release(name as *mut zend_string);
                                    }
                                    plc = (*plc).next;
                                }
                            } else {
                                newbuffer_len = (*inquery).len;
                                if php_zend_type_core::ptr_is_absent((*stmt).bound_param_map.is_null()) {
                                    (*stmt).bound_param_map = (if 0 != 0 {
                                        if ::core::mem::size_of::<HashTable>() as usize
                                            <= 8 as usize
                                        {
                                            _emalloc_8()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 16 as usize
                                        {
                                            _emalloc_16()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 24 as usize
                                        {
                                            _emalloc_24()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 32 as usize
                                        {
                                            _emalloc_32()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 40 as usize
                                        {
                                            _emalloc_40()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 48 as usize
                                        {
                                            _emalloc_48()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 56 as usize
                                        {
                                            _emalloc_56()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 64 as usize
                                        {
                                            _emalloc_64()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 80 as usize
                                        {
                                            _emalloc_80()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 96 as usize
                                        {
                                            _emalloc_96()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 112 as usize
                                        {
                                            _emalloc_112()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 128 as usize
                                        {
                                            _emalloc_128()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 160 as usize
                                        {
                                            _emalloc_160()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 192 as usize
                                        {
                                            _emalloc_192()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 224 as usize
                                        {
                                            _emalloc_224()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 256 as usize
                                        {
                                            _emalloc_256()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 320 as usize
                                        {
                                            _emalloc_320()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 384 as usize
                                        {
                                            _emalloc_384()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 448 as usize
                                        {
                                            _emalloc_448()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 512 as usize
                                        {
                                            _emalloc_512()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 640 as usize
                                        {
                                            _emalloc_640()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 768 as usize
                                        {
                                            _emalloc_768()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 896 as usize
                                        {
                                            _emalloc_896()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1024 as usize
                                        {
                                            _emalloc_1024()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1280 as usize
                                        {
                                            _emalloc_1280()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1536 as usize
                                        {
                                            _emalloc_1536()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 1792 as usize
                                        {
                                            _emalloc_1792()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2048 as usize
                                        {
                                            _emalloc_2048()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 2560 as usize
                                        {
                                            _emalloc_2560()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= 3072 as usize
                                        {
                                            _emalloc_3072()
                                        } else if ::core::mem::size_of::<HashTable>() as usize
                                            <= ZEND_MM_MAX_LARGE_SIZE
                                        {
                                            _emalloc_large(
                                                ::core::mem::size_of::<HashTable>() as size_t
                                            )
                                        } else {
                                            _emalloc_huge(
                                                ::core::mem::size_of::<HashTable>() as size_t
                                            )
                                        }
                                    } else {
                                        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                    })
                                        as *mut HashTable;
                                    _zend_hash_init(
                                        (*stmt).bound_param_map,
                                        13 as uint32_t,
                                        Some(
                                            free_param_name
                                                as unsafe extern "C" fn(*mut zval) -> (),
                                        ),
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                                plc = placeholders;
                                while php_zend_type_core::ptr_is_present(plc.is_null()) {
                                    let mut name_0: *mut zend_string = zend_string_init(
                                        (*plc).pos,
                                        (*plc).len,
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    zend_hash_index_update_ptr(
                                        (*stmt).bound_param_map,
                                        (*plc).bindno as zend_ulong,
                                        name_0 as *mut ::core::ffi::c_void,
                                    );
                                    (*plc).quoted = zend_one_char_string['?' as i32 as usize]
                                        as *mut zend_string;
                                    newbuffer_len = newbuffer_len
                                        .wrapping_sub((*plc).len.wrapping_sub(1 as size_t));
                                    plc = (*plc).next;
                                }
                            }
                            current_block = 5618949214173765771;
                        }
                    }
                    _ => {}
                }
                match current_block {
                    12166700658796258997 => {}
                    _ => {
                        *outquery = zend_string_alloc(newbuffer_len, 0 as ::core::ffi::c_int != 0)
                            as *mut zend_string;
                        newbuffer = &raw mut (**outquery).val as *mut ::core::ffi::c_char;
                        let mut ptr: *const ::core::ffi::c_char =
                            &raw mut (*inquery).val as *mut ::core::ffi::c_char;
                        plc = placeholders;
                        loop {
                            t = (*plc).pos.offset_from(ptr) as ::core::ffi::c_long as ptrdiff_t;
                            if php_zend_type_core::value_is_nonzero(t) {
                                memcpy(
                                    newbuffer as *mut ::core::ffi::c_void,
                                    ptr as *const ::core::ffi::c_void,
                                    t as size_t,
                                );
                                newbuffer = newbuffer.offset(t as isize);
                            }
                            if php_zend_type_core::ptr_is_present((*plc).quoted.is_null()) {
                                memcpy(
                                    newbuffer as *mut ::core::ffi::c_void,
                                    &raw mut (*(*plc).quoted).val as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    (*(*plc).quoted).len,
                                );
                                newbuffer = newbuffer.offset((*(*plc).quoted).len as isize);
                            } else {
                                memcpy(
                                    newbuffer as *mut ::core::ffi::c_void,
                                    (*plc).pos as *const ::core::ffi::c_void,
                                    (*plc).len,
                                );
                                newbuffer = newbuffer.offset((*plc).len as isize);
                            }
                            ptr = (*plc).pos.offset((*plc).len as isize);
                            plc = (*plc).next;
                            if php_zend_type_core::ptr_is_absent(plc.is_null()) {
                                break;
                            }
                        }
                        t = (&raw mut (*inquery).val as *mut ::core::ffi::c_char)
                            .offset((*inquery).len as isize)
                            .offset_from(ptr) as ::core::ffi::c_long
                            as ptrdiff_t;
                        if php_zend_type_core::value_is_nonzero(t) {
                            memcpy(
                                newbuffer as *mut ::core::ffi::c_void,
                                ptr as *const ::core::ffi::c_void,
                                t as size_t,
                            );
                            newbuffer = newbuffer.offset(t as isize);
                        }
                        *newbuffer = '\0' as i32 as ::core::ffi::c_char;
                        (**outquery).len = newbuffer
                            .offset_from(&raw mut (**outquery).val as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as size_t;
                        ret = 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
    }
    while php_zend_type_core::ptr_is_present(placeholders.is_null()) {
        plc = placeholders;
        placeholders = (*plc).next;
        if php_zend_type_core::ptr_is_present((*plc).quoted.is_null()) {
            zend_string_release_ex(
                (*plc).quoted as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        _efree(plc as *mut ::core::ffi::c_void);
    }
    return ret;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PDO_PARSER_BIND: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PDO_PARSER_BIND_POS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PDO_PARSER_ESCAPED_QUESTION: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PDO_PARSER_CUSTOM_QUOTE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PDO_PARSER_EOI: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PDO_PARSER_BINDNO_ESCAPED_CHAR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);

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
