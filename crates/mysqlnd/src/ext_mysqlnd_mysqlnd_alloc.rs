extern "C" {





    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    static mysqlnd_read_header_name: [::core::ffi::c_char; 0];
    static mysqlnd_read_body_name: [::core::ffi::c_char; 0];
    static mut mysqlnd_global_stats: *mut MYSQLND_STATS;
    static mut mysqlnd_globals: zend_mysqlnd_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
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
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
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
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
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
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn TRACE_ALLOC_INF_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn TRACE_ALLOC_ENTER(func_name: *const ::core::ffi::c_char) {}
static mut mysqlnd_emalloc_name: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"_mysqlnd_emalloc\0")
};
static mut mysqlnd_pemalloc_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"_mysqlnd_pemalloc\0")
};
static mut mysqlnd_ecalloc_name: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"_mysqlnd_ecalloc\0")
};
static mut mysqlnd_pecalloc_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"_mysqlnd_pecalloc\0")
};
static mut mysqlnd_erealloc_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"_mysqlnd_erealloc\0")
};
static mut mysqlnd_perealloc_name: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"_mysqlnd_perealloc\0")
};
static mut mysqlnd_efree_name: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"_mysqlnd_efree\0") };
static mut mysqlnd_pefree_name: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"_mysqlnd_pefree\0") };
static mut mysqlnd_pememdup_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"_mysqlnd_pememdup\0")
};
static mut mysqlnd_pestrndup_name: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"_mysqlnd_pestrndup\0")
};
static mut mysqlnd_pestrdup_name: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"_mysqlnd_pestrdup\0")
};
#[no_mangle]
pub static mut mysqlnd_debug_std_no_trace_funcs: [*const ::core::ffi::c_char; 12] = unsafe {
    [
        &raw const mysqlnd_emalloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_ecalloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_efree_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_erealloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_pemalloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_pecalloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_pefree_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_perealloc_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_pestrndup_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_read_header_name as *const ::core::ffi::c_char,
        &raw const mysqlnd_read_body_name as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ]
};
pub const EXTRA_SIZE: usize = (::core::mem::size_of::<size_t>() as usize)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as usize)
    & ZEND_MM_ALIGNMENT_MASK;
unsafe extern "C" fn _mysqlnd_emalloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_emalloc_name as *const ::core::ffi::c_char);
    ret = if 0 != 0 {
        if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 8 as size_t
        {
            _emalloc_8()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 16 as size_t
        {
            _emalloc_16()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 24 as size_t
        {
            _emalloc_24()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 32 as size_t
        {
            _emalloc_32()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 40 as size_t
        {
            _emalloc_40()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 48 as size_t
        {
            _emalloc_48()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 56 as size_t
        {
            _emalloc_56()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 64 as size_t
        {
            _emalloc_64()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 80 as size_t
        {
            _emalloc_80()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 96 as size_t
        {
            _emalloc_96()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 112 as size_t
        {
            _emalloc_112()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 128 as size_t
        {
            _emalloc_128()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 160 as size_t
        {
            _emalloc_160()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 192 as size_t
        {
            _emalloc_192()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 224 as size_t
        {
            _emalloc_224()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 256 as size_t
        {
            _emalloc_256()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 320 as size_t
        {
            _emalloc_320()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 384 as size_t
        {
            _emalloc_384()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 448 as size_t
        {
            _emalloc_448()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 512 as size_t
        {
            _emalloc_512()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 640 as size_t
        {
            _emalloc_640()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 768 as size_t
        {
            _emalloc_768()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 896 as size_t
        {
            _emalloc_896()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            })
        } else {
            _emalloc_huge(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            })
        }
    } else {
        _emalloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        })
    };
    TRACE_ALLOC_INF_FMT(
        b"size=%zu ptr=%p\0" as *const u8 as *const ::core::ffi::c_char,
        size,
        ret,
    );
    if collect_memory_statistics {
        *(ret as *mut size_t) = size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = STAT_MEM_EMALLOC_COUNT;
            let mut _s2: enum_mysqlnd_collected_stats = STAT_MEM_EMALLOC_AMOUNT;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh21 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh21 = (*fresh21).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh22 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh22 = (*fresh22).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_pemalloc(
    mut size: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pemalloc_name as *const ::core::ffi::c_char);
    ret = if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        })
    } else if 0 != 0 {
        if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 8 as size_t
        {
            _emalloc_8()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 16 as size_t
        {
            _emalloc_16()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 24 as size_t
        {
            _emalloc_24()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 32 as size_t
        {
            _emalloc_32()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 40 as size_t
        {
            _emalloc_40()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 48 as size_t
        {
            _emalloc_48()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 56 as size_t
        {
            _emalloc_56()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 64 as size_t
        {
            _emalloc_64()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 80 as size_t
        {
            _emalloc_80()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 96 as size_t
        {
            _emalloc_96()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 112 as size_t
        {
            _emalloc_112()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 128 as size_t
        {
            _emalloc_128()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 160 as size_t
        {
            _emalloc_160()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 192 as size_t
        {
            _emalloc_192()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 224 as size_t
        {
            _emalloc_224()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 256 as size_t
        {
            _emalloc_256()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 320 as size_t
        {
            _emalloc_320()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 384 as size_t
        {
            _emalloc_384()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 448 as size_t
        {
            _emalloc_448()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 512 as size_t
        {
            _emalloc_512()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 640 as size_t
        {
            _emalloc_640()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 768 as size_t
        {
            _emalloc_768()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 896 as size_t
        {
            _emalloc_896()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        }) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            })
        } else {
            _emalloc_huge(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            })
        }
    } else {
        _emalloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        })
    };
    TRACE_ALLOC_INF_FMT(
        b"size=%zu ptr=%p persistent=%u\0" as *const u8 as *const ::core::ffi::c_char,
        size,
        ret,
        persistent as ::core::ffi::c_int,
    );
    if collect_memory_statistics {
        let mut s1: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_MALLOC_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_EMALLOC_COUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        let mut s2: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_MALLOC_AMOUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_EMALLOC_AMOUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        *(ret as *mut size_t) = size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = s1 as enum_mysqlnd_collected_stats;
            let mut _s2: enum_mysqlnd_collected_stats = s2 as enum_mysqlnd_collected_stats;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh19 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh19 = (*fresh19).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh20 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh20 = (*fresh20).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_ecalloc(
    mut nmemb: ::core::ffi::c_uint,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_ecalloc_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(
        b"before: %zu\0" as *const u8 as *const ::core::ffi::c_char,
        zend_memory_usage(php_zend_type_core::value_is_nonzero(FALSE)),
    );
    ret = _ecalloc(
        nmemb as size_t,
        if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            size
        },
    );
    TRACE_ALLOC_INF_FMT(
        b"after : %zu\0" as *const u8 as *const ::core::ffi::c_char,
        zend_memory_usage(php_zend_type_core::value_is_nonzero(FALSE)),
    );
    TRACE_ALLOC_INF_FMT(
        b"size=%zu ptr=%p\0" as *const u8 as *const ::core::ffi::c_char,
        size,
        ret,
    );
    if collect_memory_statistics {
        *(ret as *mut size_t) = size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = STAT_MEM_ECALLOC_COUNT;
            let mut _s2: enum_mysqlnd_collected_stats = STAT_MEM_ECALLOC_AMOUNT;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh17 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh17 = (*fresh17).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh18 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh18 = (*fresh18).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_pecalloc(
    mut nmemb: ::core::ffi::c_uint,
    mut size: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pecalloc_name as *const ::core::ffi::c_char);
    ret = if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(
            nmemb as size_t,
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            },
        )
    } else {
        _ecalloc(
            nmemb as size_t,
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                size
            },
        )
    };
    TRACE_ALLOC_INF_FMT(
        b"size=%zu ptr=%p\0" as *const u8 as *const ::core::ffi::c_char,
        size,
        ret,
    );
    if collect_memory_statistics {
        let mut s1: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_CALLOC_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_ECALLOC_COUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        let mut s2: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_CALLOC_AMOUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_ECALLOC_AMOUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        *(ret as *mut size_t) = size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = s1 as enum_mysqlnd_collected_stats;
            let mut _s2: enum_mysqlnd_collected_stats = s2 as enum_mysqlnd_collected_stats;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh15 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh15 = (*fresh15).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh16 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh16 = (*fresh16).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_erealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut new_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    let mut old_size: size_t = if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(ptr.is_null())
    {
        *((ptr as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::size_of::<size_t>() as usize as isize)) as *mut size_t)
    } else {
        0 as size_t
    };
    TRACE_ALLOC_ENTER(&raw const mysqlnd_erealloc_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(
        b"ptr=%p old_size=%zu, new_size=%zu\0" as *const u8 as *const ::core::ffi::c_char,
        ptr,
        old_size,
        new_size,
    );
    ret = _erealloc(
        if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
            (ptr as *mut ::core::ffi::c_char).offset(
                -(((::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(8 as ::core::ffi::c_int as usize)
                    .wrapping_sub(1 as usize)
                    & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                    as isize),
            ) as *mut ::core::ffi::c_void
        } else {
            ptr
        },
        if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            new_size.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            new_size
        },
    );
    TRACE_ALLOC_INF_FMT(
        b"new_ptr=%p\0" as *const u8 as *const ::core::ffi::c_char,
        ret as *mut ::core::ffi::c_char,
    );
    if collect_memory_statistics {
        *(ret as *mut size_t) = new_size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = new_size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = STAT_MEM_EREALLOC_COUNT;
            let mut _s2: enum_mysqlnd_collected_stats = STAT_MEM_EREALLOC_AMOUNT;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh13 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh13 = (*fresh13).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh14 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh14 = (*fresh14).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_perealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut new_size: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    let mut old_size: size_t = if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(ptr.is_null())
    {
        *((ptr as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::size_of::<size_t>() as usize as isize)) as *mut size_t)
    } else {
        0 as size_t
    };
    TRACE_ALLOC_ENTER(&raw const mysqlnd_perealloc_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(
        b"ptr=%p old_size=%zu new_size=%zu   persistent=%u\0" as *const u8
            as *const ::core::ffi::c_char,
        ptr,
        old_size,
        new_size,
        persistent as ::core::ffi::c_int,
    );
    ret = if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_realloc(
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
                (ptr as *mut ::core::ffi::c_char).offset(
                    -(((::core::mem::size_of::<size_t>() as usize)
                        .wrapping_add(8 as ::core::ffi::c_int as usize)
                        .wrapping_sub(1 as usize)
                        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                        as isize),
                ) as *mut ::core::ffi::c_void
            } else {
                ptr
            },
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                new_size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                new_size
            },
        )
    } else {
        _erealloc(
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
                (ptr as *mut ::core::ffi::c_char).offset(
                    -(((::core::mem::size_of::<size_t>() as usize)
                        .wrapping_add(8 as ::core::ffi::c_int as usize)
                        .wrapping_sub(1 as usize)
                        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                        as isize),
                ) as *mut ::core::ffi::c_void
            } else {
                ptr
            },
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                new_size.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                new_size
            },
        )
    };
    TRACE_ALLOC_INF_FMT(
        b"new_ptr=%p\0" as *const u8 as *const ::core::ffi::c_char,
        ret as *mut ::core::ffi::c_char,
    );
    if collect_memory_statistics {
        let mut s1: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_REALLOC_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_EREALLOC_COUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        let mut s2: mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_REALLOC_AMOUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_EREALLOC_AMOUNT as ::core::ffi::c_int
        }) as mysqlnd_collected_stats;
        *(ret as *mut size_t) = new_size;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = new_size as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = s1 as enum_mysqlnd_collected_stats;
            let mut _s2: enum_mysqlnd_collected_stats = s2 as enum_mysqlnd_collected_stats;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh11 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh11 = (*fresh11).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh12 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh12 = (*fresh12).wrapping_add(v2);
            }
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (ret as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut ::core::ffi::c_void
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_efree(mut ptr: *mut ::core::ffi::c_void) {
    let mut free_amount: size_t = 0 as size_t;
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_efree_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(b"ptr=%p\0" as *const u8 as *const ::core::ffi::c_char, ptr);
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        if collect_memory_statistics {
            free_amount = *((ptr as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<size_t>() as usize as isize))
                as *mut size_t);
            TRACE_ALLOC_INF_FMT(
                b"ptr=%p size=%zu\0" as *const u8 as *const ::core::ffi::c_char,
                (ptr as *mut ::core::ffi::c_char)
                    .offset(-(::core::mem::size_of::<size_t>() as usize as isize)),
                free_amount,
            );
        }
        _efree(
            if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
                (ptr as *mut ::core::ffi::c_char).offset(
                    -(((::core::mem::size_of::<size_t>() as usize)
                        .wrapping_add(8 as ::core::ffi::c_int as usize)
                        .wrapping_sub(1 as usize)
                        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                        as isize),
                ) as *mut ::core::ffi::c_void
            } else {
                ptr
            },
        );
    }
    if collect_memory_statistics {
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = free_amount as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = STAT_MEM_EFREE_COUNT;
            let mut _s2: enum_mysqlnd_collected_stats = STAT_MEM_EFREE_AMOUNT;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh9 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh9 = (*fresh9).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh10 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh10 = (*fresh10).wrapping_add(v2);
            }
        }
    }
}
unsafe extern "C" fn _mysqlnd_pefree(mut ptr: *mut ::core::ffi::c_void, mut persistent: bool) {
    let mut free_amount: size_t = 0 as size_t;
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pefree_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(
        b"ptr=%p persistent=%u\0" as *const u8 as *const ::core::ffi::c_char,
        ptr,
        persistent as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        if collect_memory_statistics {
            free_amount = *((ptr as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<size_t>() as usize as isize))
                as *mut size_t);
            TRACE_ALLOC_INF_FMT(
                b"ptr=%p size=%zu\0" as *const u8 as *const ::core::ffi::c_char,
                (ptr as *mut ::core::ffi::c_char)
                    .offset(-(::core::mem::size_of::<size_t>() as usize as isize)),
                free_amount,
            );
        }
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free(
                if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
                    (ptr as *mut ::core::ffi::c_char).offset(
                        -(((::core::mem::size_of::<size_t>() as usize)
                            .wrapping_add(8 as ::core::ffi::c_int as usize)
                            .wrapping_sub(1 as usize)
                            & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                            as isize),
                    ) as *mut ::core::ffi::c_void
                } else {
                    ptr
                },
            );
        } else {
            _efree(
                if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptr.is_null()) {
                    (ptr as *mut ::core::ffi::c_char).offset(
                        -(((::core::mem::size_of::<size_t>() as usize)
                            .wrapping_add(8 as ::core::ffi::c_int as usize)
                            .wrapping_sub(1 as usize)
                            & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                            as isize),
                    ) as *mut ::core::ffi::c_void
                } else {
                    ptr
                },
            );
        };
    }
    if collect_memory_statistics {
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(_p_s.is_null()) {
            let mut v1: uint64_t = 1 as ::core::ffi::c_int as uint64_t;
            let mut v2: uint64_t = free_amount as uint64_t;
            let mut _s1: enum_mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                STAT_MEM_FREE_COUNT as ::core::ffi::c_int
            } else {
                STAT_MEM_EFREE_COUNT as ::core::ffi::c_int
            })
                as enum_mysqlnd_collected_stats;
            let mut _s2: enum_mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                STAT_MEM_FREE_AMOUNT as ::core::ffi::c_int
            } else {
                STAT_MEM_EFREE_AMOUNT as ::core::ffi::c_int
            })
                as enum_mysqlnd_collected_stats;
            if _s1 as size_t != (*_p_s).count {
                let ref mut fresh7 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s1 as isize);
                *fresh7 = (*fresh7).wrapping_add(v1);
            }
            if _s2 as size_t != (*_p_s).count {
                let ref mut fresh8 =
                    *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s2 as isize);
                *fresh8 = (*fresh8).wrapping_add(v2);
            }
        }
    }
}
unsafe extern "C" fn _mysqlnd_pememdup(
    ptr: *const ::core::ffi::c_char,
    mut length: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pememdup_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(b"ptr=%p\0" as *const u8 as *const ::core::ffi::c_char, ptr);
    ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        })
    } else if 0 != 0 {
        if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 8 as size_t
        {
            _emalloc_8()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 16 as size_t
        {
            _emalloc_16()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 24 as size_t
        {
            _emalloc_24()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 32 as size_t
        {
            _emalloc_32()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 40 as size_t
        {
            _emalloc_40()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 48 as size_t
        {
            _emalloc_48()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 56 as size_t
        {
            _emalloc_56()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 64 as size_t
        {
            _emalloc_64()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 80 as size_t
        {
            _emalloc_80()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 96 as size_t
        {
            _emalloc_96()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 112 as size_t
        {
            _emalloc_112()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 128 as size_t
        {
            _emalloc_128()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 160 as size_t
        {
            _emalloc_160()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 192 as size_t
        {
            _emalloc_192()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 224 as size_t
        {
            _emalloc_224()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 256 as size_t
        {
            _emalloc_256()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 320 as size_t
        {
            _emalloc_320()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 384 as size_t
        {
            _emalloc_384()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 448 as size_t
        {
            _emalloc_448()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 512 as size_t
        {
            _emalloc_512()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 640 as size_t
        {
            _emalloc_640()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 768 as size_t
        {
            _emalloc_768()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 896 as size_t
        {
            _emalloc_896()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                length.wrapping_add(1 as size_t).wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                length.wrapping_add(1 as size_t)
            })
        } else {
            _emalloc_huge(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                length.wrapping_add(1 as size_t).wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                length.wrapping_add(1 as size_t)
            })
        }
    } else {
        _emalloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        })
    }) as *mut ::core::ffi::c_char;
    let mut dest: *mut ::core::ffi::c_char =
        if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
            ret.offset(EXTRA_SIZE as isize)
        } else {
            ret
        };
    memcpy(
        dest as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        length,
    );
    if collect_memory_statistics {
        *(ret as *mut size_t) = length;
        let mut _s: enum_mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_DUP_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_EDUP_COUNT as ::core::ffi::c_int
        }) as enum_mysqlnd_collected_stats;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh6 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh6 = (*fresh6).wrapping_add(1 as uint64_t);
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        ret.offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        )
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_pestrndup(
    ptr: *const ::core::ffi::c_char,
    mut length: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pestrndup_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(b"ptr=%p\0" as *const u8 as *const ::core::ffi::c_char, ptr);
    ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        })
    } else if 0 != 0 {
        if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 8 as size_t
        {
            _emalloc_8()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 16 as size_t
        {
            _emalloc_16()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 24 as size_t
        {
            _emalloc_24()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 32 as size_t
        {
            _emalloc_32()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 40 as size_t
        {
            _emalloc_40()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 48 as size_t
        {
            _emalloc_48()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 56 as size_t
        {
            _emalloc_56()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 64 as size_t
        {
            _emalloc_64()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 80 as size_t
        {
            _emalloc_80()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 96 as size_t
        {
            _emalloc_96()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 112 as size_t
        {
            _emalloc_112()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 128 as size_t
        {
            _emalloc_128()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 160 as size_t
        {
            _emalloc_160()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 192 as size_t
        {
            _emalloc_192()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 224 as size_t
        {
            _emalloc_224()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 256 as size_t
        {
            _emalloc_256()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 320 as size_t
        {
            _emalloc_320()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 384 as size_t
        {
            _emalloc_384()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 448 as size_t
        {
            _emalloc_448()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 512 as size_t
        {
            _emalloc_512()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 640 as size_t
        {
            _emalloc_640()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 768 as size_t
        {
            _emalloc_768()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 896 as size_t
        {
            _emalloc_896()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        }) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                length.wrapping_add(1 as size_t).wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                length.wrapping_add(1 as size_t)
            })
        } else {
            _emalloc_huge(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                length.wrapping_add(1 as size_t).wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                length.wrapping_add(1 as size_t)
            })
        }
    } else {
        _emalloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            length.wrapping_add(1 as size_t).wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            length.wrapping_add(1 as size_t)
        })
    }) as *mut ::core::ffi::c_char;
    let mut l: size_t = length;
    let mut p: *mut ::core::ffi::c_char = ptr as *mut ::core::ffi::c_char;
    let mut dest: *mut ::core::ffi::c_char =
        if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
            ret.offset(EXTRA_SIZE as isize)
        } else {
            ret
        };
    while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int) && {
        let fresh2 = l;
        l = l.wrapping_sub(1);
        php_zend_type_core::value_is_nonzero(fresh2)
    } {
        let fresh3 = p;
        p = p.offset(1);
        let fresh4 = dest;
        dest = dest.offset(1);
        *fresh4 = *fresh3;
    }
    *dest = '\0' as i32 as ::core::ffi::c_char;
    if collect_memory_statistics {
        *(ret as *mut size_t) = length;
        let mut _s: enum_mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_STRNDUP_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_ESTRNDUP_COUNT as ::core::ffi::c_int
        }) as enum_mysqlnd_collected_stats;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh5 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh5 = (*fresh5).wrapping_add(1 as uint64_t);
        }
    }
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        ret.offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        )
    } else {
        ret
    };
}
unsafe extern "C" fn _mysqlnd_pestrdup(
    ptr: *const ::core::ffi::c_char,
    mut persistent: bool,
) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0 as size_t,
    };
    let mut p: *const ::core::ffi::c_char = ptr;
    let mut collect_memory_statistics: bool = mysqlnd_globals.collect_memory_statistics;
    TRACE_ALLOC_ENTER(&raw const mysqlnd_pestrdup_name as *const ::core::ffi::c_char);
    TRACE_ALLOC_INF_FMT(b"ptr=%p\0" as *const u8 as *const ::core::ffi::c_char, ptr);
    loop {
        smart_str_appendc(&raw mut tmp_str, *p);
        let fresh0 = p;
        p = p.offset(1);
        if !(*fresh0 != 0) {
            break;
        }
    }
    ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        })
    } else if 0 != 0 {
        if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 8 as size_t
        {
            _emalloc_8()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 16 as size_t
        {
            _emalloc_16()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 24 as size_t
        {
            _emalloc_24()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 32 as size_t
        {
            _emalloc_32()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 40 as size_t
        {
            _emalloc_40()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 48 as size_t
        {
            _emalloc_48()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 56 as size_t
        {
            _emalloc_56()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 64 as size_t
        {
            _emalloc_64()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 80 as size_t
        {
            _emalloc_80()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 96 as size_t
        {
            _emalloc_96()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 112 as size_t
        {
            _emalloc_112()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 128 as size_t
        {
            _emalloc_128()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 160 as size_t
        {
            _emalloc_160()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 192 as size_t
        {
            _emalloc_192()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 224 as size_t
        {
            _emalloc_224()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 256 as size_t
        {
            _emalloc_256()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 320 as size_t
        {
            _emalloc_320()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 384 as size_t
        {
            _emalloc_384()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 448 as size_t
        {
            _emalloc_448()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 512 as size_t
        {
            _emalloc_512()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 640 as size_t
        {
            _emalloc_640()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 768 as size_t
        {
            _emalloc_768()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 896 as size_t
        {
            _emalloc_896()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        }) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                (*tmp_str.s).len.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                (*tmp_str.s).len
            })
        } else {
            _emalloc_huge(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
                (*tmp_str.s).len.wrapping_add(
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                (*tmp_str.s).len
            })
        }
    } else {
        _emalloc(if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
            (*tmp_str.s).len.wrapping_add(
                (::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            (*tmp_str.s).len
        })
    }) as *mut ::core::ffi::c_char;
    memcpy(
        (if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
            ret.offset(EXTRA_SIZE as isize)
        } else {
            ret
        }) as *mut ::core::ffi::c_void,
        &raw mut (*tmp_str.s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*tmp_str.s).len,
    );
    if php_zend_type_core::ptr_is_present(ret.is_null()) && php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) {
        *(ret as *mut size_t) = (*tmp_str.s).len;
        let mut _s: enum_mysqlnd_collected_stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            STAT_MEM_STRDUP_COUNT as ::core::ffi::c_int
        } else {
            STAT_MEM_ESTRDUP_COUNT as ::core::ffi::c_int
        }) as enum_mysqlnd_collected_stats;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh1 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh1 = (*fresh1).wrapping_add(1 as uint64_t);
        }
    }
    smart_str_free(&raw mut tmp_str);
    return if php_zend_type_core::value_is_nonzero(collect_memory_statistics as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ret.is_null()) {
        ret.offset(
            ((::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
                as isize,
        )
    } else {
        ret
    };
}
#[no_mangle]
pub static mut mysqlnd_allocator: st_mysqlnd_allocator_methods = unsafe {
    st_mysqlnd_allocator_methods {
        m_emalloc: Some(
            _mysqlnd_emalloc as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
        ),
        m_pemalloc: Some(
            _mysqlnd_pemalloc as unsafe extern "C" fn(size_t, bool) -> *mut ::core::ffi::c_void,
        ),
        m_ecalloc: Some(
            _mysqlnd_ecalloc
                as unsafe extern "C" fn(::core::ffi::c_uint, size_t) -> *mut ::core::ffi::c_void,
        ),
        m_pecalloc: Some(
            _mysqlnd_pecalloc
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    size_t,
                    bool,
                ) -> *mut ::core::ffi::c_void,
        ),
        m_erealloc: Some(
            _mysqlnd_erealloc
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        m_perealloc: Some(
            _mysqlnd_perealloc
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    bool,
                ) -> *mut ::core::ffi::c_void,
        ),
        m_efree: Some(_mysqlnd_efree as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        m_pefree: Some(
            _mysqlnd_pefree as unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> (),
        ),
        m_pememdup: Some(
            _mysqlnd_pememdup
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut ::core::ffi::c_char,
        ),
        m_pestrndup: Some(
            _mysqlnd_pestrndup
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut ::core::ffi::c_char,
        ),
        m_pestrdup: Some(
            _mysqlnd_pestrdup
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    bool,
                ) -> *mut ::core::ffi::c_char,
        ),
    }
};
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 563262337568702815;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 563262337568702815;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        563262337568702815 => {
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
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
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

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
