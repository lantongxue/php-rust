extern "C" {





    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn getpid() -> __pid_t;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add_empty_element(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_stack_init(stack: *mut zend_stack, size: ::core::ffi::c_int);
    fn zend_stack_push(
        stack: *mut zend_stack,
        element: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zend_stack_top(stack: *const zend_stack) -> *mut ::core::ffi::c_void;
    fn zend_stack_del_top(stack: *mut zend_stack);
    fn zend_stack_destroy(stack: *mut zend_stack);
    fn zend_stack_count(stack: *const zend_stack) -> ::core::ffi::c_int;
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
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn mysqlnd_plugin_register_ex(plugin: *mut st_mysqlnd_plugin_header) -> ::core::ffi::c_uint;
    fn localtime(__timer: *const time_t) -> *mut tm;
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
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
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
pub type zend_stat_t = stat;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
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
    pub plugin_stats: C2RustUnnamed_16,
    pub m: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub plugin_shutdown: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> enum_func_status>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub values: *mut MYSQLND_STATS,
    pub names: *const MYSQLND_STRING,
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
pub struct st_mysqlnd_plugin_trace_log {
    pub plugin_header: st_mysqlnd_plugin_header,
    pub methods: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub trace_instance_init:
        Option<unsafe extern "C" fn(*mut *const ::core::ffi::c_char) -> *mut MYSQLND_DEBUG>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_dbg_function_profile {
    pub calls: uint64_t,
    pub min_own: uint64_t,
    pub max_own: uint64_t,
    pub avg_own: uint64_t,
    pub own_underporm_calls: uint64_t,
    pub min_in_calls: uint64_t,
    pub max_in_calls: uint64_t,
    pub avg_in_calls: uint64_t,
    pub in_calls_underporm_calls: uint64_t,
    pub min_total: uint64_t,
    pub max_total: uint64_t,
    pub avg_total: uint64_t,
    pub total_underporm_calls: uint64_t,
}
pub const PARSER_WAIT_COLON: mysqlnd_debug_parser_state = 1;
pub type mysqlnd_debug_parser_state = ::core::ffi::c_uint;
pub const PARSER_WAIT_VALUE: mysqlnd_debug_parser_state = 2;
pub const PARSER_WAIT_MODIFIER: mysqlnd_debug_parser_state = 0;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(size)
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
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL_0;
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
        return NULL_0;
    };
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_TIME: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_TRACE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_PID: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_LINE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_FILE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_DUMP_LEVEL: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_APPEND: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_FLUSH: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_TRACE_MEMORY_CALLS: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const MYSQLND_DEBUG_PROFILE_CALLS: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
pub const MYSQLND_VERSION_ID: ::core::ffi::c_int = PHP_VERSION_ID;
pub const MYSQLND_PLUGIN_API_VERSION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static mut mysqlnd_debug_default_trace_file: *const ::core::ffi::c_char =
    b"/tmp/mysqlnd.trace\0" as *const u8 as *const ::core::ffi::c_char;
static mut mysqlnd_debug_empty_string: *const ::core::ffi::c_char =
    b"\0" as *const u8 as *const ::core::ffi::c_char;
unsafe extern "C" fn mysqlnd_mysqlnd_debug_open_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mut reopen: bool,
) -> enum_func_status {
    if php_zend_type_core::ptr_is_absent((*self_0).file_name.is_null()) {
        return FAIL;
    }
    (*self_0).stream = _php_stream_open_wrapper_ex(
        (*self_0).file_name,
        if php_zend_type_core::value_is_one(reopen as ::core::ffi::c_int)
            || (*self_0).flags & 64 as ::core::ffi::c_uint != 0
        {
            b"ab\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"wb\0" as *const u8 as *const ::core::ffi::c_char
        },
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    return (if php_zend_type_core::ptr_is_present((*self_0).stream.is_null()) {
        PASS as ::core::ffi::c_int
    } else {
        FAIL as ::core::ffi::c_int
    }) as enum_func_status;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_log_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mut line: ::core::ffi::c_uint,
    file: *const ::core::ffi::c_char,
    mut level: ::core::ffi::c_uint,
    mut type_0: *const ::core::ffi::c_char,
    mut message: *const ::core::ffi::c_char,
) -> enum_func_status {
    let mut pipe_buffer: [::core::ffi::c_char; 512] = [0; 512];
    let mut ret: enum_func_status = PASS;
    let mut i: ::core::ffi::c_int = 0;
    let mut message_line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut message_line_len: ::core::ffi::c_uint = 0;
    let mut flags: ::core::ffi::c_uint = (*self_0).flags;
    let mut pid_buffer: [::core::ffi::c_char; 10] = [0; 10];
    let mut time_buffer: [::core::ffi::c_char; 30] = [0; 30];
    let mut file_buffer: [::core::ffi::c_char; 200] = [0; 200];
    let mut line_buffer: [::core::ffi::c_char; 6] = [0; 6];
    let mut level_buffer: [::core::ffi::c_char; 7] = [0; 7];
    if php_zend_type_core::ptr_is_absent((*self_0).stream.is_null())
        && FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*(*self_0).m).open.expect("non-null function pointer")(self_0, php_zend_type_core::value_is_nonzero(FALSE))
                as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if level == -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint {
        level = zend_stack_count(&raw mut (*self_0).call_stack) as ::core::ffi::c_uint;
    }
    i = (if (level as usize)
        < (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_div(2 as usize)
            .wrapping_sub(1 as usize)
    {
        level as usize
    } else {
        (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_div(2 as usize)
            .wrapping_sub(1 as usize)
    }) as ::core::ffi::c_int;
    pipe_buffer[(i * 2 as ::core::ffi::c_int) as usize] = '\0' as i32 as ::core::ffi::c_char;
    while i > 0 as ::core::ffi::c_int {
        pipe_buffer[(i * 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
            ' ' as i32 as ::core::ffi::c_char;
        pipe_buffer[(i * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) as usize] =
            '|' as i32 as ::core::ffi::c_char;
        i -= 1;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_PID as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut pid_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%5u: \0" as *const u8 as *const ::core::ffi::c_char,
            (*self_0).pid,
        );
        pid_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_TIME as ::core::ffi::c_uint) {
        let mut tv: timeval = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        let mut tm_p: *mut tm = ::core::ptr::null_mut::<tm>();
        if gettimeofday(&raw mut tv, NULL_1) != -(1 as ::core::ffi::c_int) {
            let sec: time_t = tv.tv_sec as time_t;
            tm_p = localtime(&raw const sec);
            if php_zend_type_core::ptr_is_present(tm_p.is_null()) {
                ap_php_snprintf(
                    &raw mut time_buffer as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    b"%02d:%02d:%02d.%06d \0" as *const u8 as *const ::core::ffi::c_char,
                    (*tm_p).tm_hour,
                    (*tm_p).tm_min,
                    (*tm_p).tm_sec,
                    tv.tv_usec as ::core::ffi::c_int,
                );
                time_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                    .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
            } else {
                time_buffer[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
        }
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_FILE as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut file_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 200]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%14s: \0" as *const u8 as *const ::core::ffi::c_char,
            file,
        );
        file_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 200]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_LINE as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut line_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%5u: \0" as *const u8 as *const ::core::ffi::c_char,
            line,
        );
        line_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_LEVEL as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut level_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%4u: \0" as *const u8 as *const ::core::ffi::c_char,
            level,
        );
        level_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    message_line_len = zend_spprintf(
        &raw mut message_line,
        0 as size_t,
        b"%s%s%s%s%s%s%s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        if flags & 4 as ::core::ffi::c_uint != 0 {
            &raw mut pid_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 1 as ::core::ffi::c_uint != 0 {
            &raw mut time_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 16 as ::core::ffi::c_uint != 0 {
            &raw mut file_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 8 as ::core::ffi::c_uint != 0 {
            &raw mut line_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 32 as ::core::ffi::c_uint != 0 {
            &raw mut level_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut pipe_buffer as *mut ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(type_0.is_null()) {
            type_0
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        message,
    ) as ::core::ffi::c_uint;
    ret = (if _php_stream_write((*self_0).stream, message_line, message_line_len as size_t) != 0 {
        PASS as ::core::ffi::c_int
    } else {
        FAIL as ::core::ffi::c_int
    }) as enum_func_status;
    _efree(message_line as *mut ::core::ffi::c_void);
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_FLUSH as ::core::ffi::c_uint) {
        (*(*self_0).m).close.expect("non-null function pointer")(self_0);
        (*(*self_0).m).open.expect("non-null function pointer")(self_0, php_zend_type_core::value_is_nonzero(TRUE));
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_log_va_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mut line: ::core::ffi::c_uint,
    file: *const ::core::ffi::c_char,
    mut level: ::core::ffi::c_uint,
    mut type_0: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> enum_func_status {
    let mut pipe_buffer: [::core::ffi::c_char; 512] = [0; 512];
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: enum_func_status = PASS;
    let mut message_line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut message_line_len: ::core::ffi::c_uint = 0;
    let mut args_0: ::core::ffi::VaList<'_>;
    let mut flags: ::core::ffi::c_uint = (*self_0).flags;
    let mut pid_buffer: [::core::ffi::c_char; 10] = [0; 10];
    let mut time_buffer: [::core::ffi::c_char; 30] = [0; 30];
    let mut file_buffer: [::core::ffi::c_char; 200] = [0; 200];
    let mut line_buffer: [::core::ffi::c_char; 6] = [0; 6];
    let mut level_buffer: [::core::ffi::c_char; 7] = [0; 7];
    if php_zend_type_core::ptr_is_absent((*self_0).stream.is_null())
        && FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*(*self_0).m).open.expect("non-null function pointer")(self_0, php_zend_type_core::value_is_nonzero(FALSE))
                as ::core::ffi::c_uint
    {
        return FAIL;
    }
    if level == -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint {
        level = zend_stack_count(&raw mut (*self_0).call_stack) as ::core::ffi::c_uint;
    }
    i = (if (level as usize)
        < (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_div(2 as usize)
            .wrapping_sub(1 as usize)
    {
        level as usize
    } else {
        (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_div(2 as usize)
            .wrapping_sub(1 as usize)
    }) as ::core::ffi::c_int;
    pipe_buffer[(i * 2 as ::core::ffi::c_int) as usize] = '\0' as i32 as ::core::ffi::c_char;
    while i > 0 as ::core::ffi::c_int {
        pipe_buffer[(i * 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
            ' ' as i32 as ::core::ffi::c_char;
        pipe_buffer[(i * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) as usize] =
            '|' as i32 as ::core::ffi::c_char;
        i -= 1;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_PID as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut pid_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%5u: \0" as *const u8 as *const ::core::ffi::c_char,
            (*self_0).pid,
        );
        pid_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_TIME as ::core::ffi::c_uint) {
        let mut tv: timeval = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        let mut tm_p: *mut tm = ::core::ptr::null_mut::<tm>();
        if gettimeofday(&raw mut tv, NULL_1) != -(1 as ::core::ffi::c_int) {
            let sec: time_t = tv.tv_sec as time_t;
            tm_p = localtime(&raw const sec);
            if php_zend_type_core::ptr_is_present(tm_p.is_null()) {
                ap_php_snprintf(
                    &raw mut time_buffer as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    b"%02d:%02d:%02d.%06d \0" as *const u8 as *const ::core::ffi::c_char,
                    (*tm_p).tm_hour,
                    (*tm_p).tm_min,
                    (*tm_p).tm_sec,
                    tv.tv_usec as ::core::ffi::c_int,
                );
                time_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                    .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
            } else {
                time_buffer[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
        }
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_FILE as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut file_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 200]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%14s: \0" as *const u8 as *const ::core::ffi::c_char,
            file,
        );
        file_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 200]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_LINE as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut line_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%5u: \0" as *const u8 as *const ::core::ffi::c_char,
            line,
        );
        line_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_DUMP_LEVEL as ::core::ffi::c_uint) {
        ap_php_snprintf(
            &raw mut level_buffer as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"%4u: \0" as *const u8 as *const ::core::ffi::c_char,
            level,
        );
        level_buffer[(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    args_0 = args.clone();
    zend_vspprintf(&raw mut buffer, 0 as size_t, format, args_0.clone());
    message_line_len = zend_spprintf(
        &raw mut message_line,
        0 as size_t,
        b"%s%s%s%s%s%s%s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        if flags & 4 as ::core::ffi::c_uint != 0 {
            &raw mut pid_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 1 as ::core::ffi::c_uint != 0 {
            &raw mut time_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 16 as ::core::ffi::c_uint != 0 {
            &raw mut file_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 8 as ::core::ffi::c_uint != 0 {
            &raw mut line_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if flags & 32 as ::core::ffi::c_uint != 0 {
            &raw mut level_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut pipe_buffer as *mut ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(type_0.is_null()) {
            type_0
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        buffer,
    ) as ::core::ffi::c_uint;
    _efree(buffer as *mut ::core::ffi::c_void);
    ret = (if _php_stream_write((*self_0).stream, message_line, message_line_len as size_t) != 0 {
        PASS as ::core::ffi::c_int
    } else {
        FAIL as ::core::ffi::c_int
    }) as enum_func_status;
    _efree(message_line as *mut ::core::ffi::c_void);
    if php_zend_type_core::flags_any_set(flags, MYSQLND_DEBUG_FLUSH as ::core::ffi::c_uint) {
        (*(*self_0).m).close.expect("non-null function pointer")(self_0);
        (*(*self_0).m).open.expect("non-null function pointer")(self_0, php_zend_type_core::value_is_nonzero(TRUE));
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_func_enter_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mut line: ::core::ffi::c_uint,
    file: *const ::core::ffi::c_char,
    func_name: *const ::core::ffi::c_char,
    mut func_name_len: ::core::ffi::c_uint,
) -> bool {
    if php_zend_type_core::flags_are_clear((*self_0).flags, MYSQLND_DEBUG_DUMP_TRACE as ::core::ffi::c_uint)
        || php_zend_type_core::ptr_is_absent((*self_0).file_name.is_null())
    {
        return php_zend_type_core::value_is_nonzero(FALSE);
    }
    if zend_stack_count(&raw mut (*self_0).call_stack) as uint32_t
        >= (*self_0).nest_level_limit as uint32_t
    {
        return php_zend_type_core::value_is_nonzero(FALSE);
    }
    if php_zend_type_core::flags_are_clear((*self_0).flags, MYSQLND_DEBUG_TRACE_MEMORY_CALLS as ::core::ffi::c_uint)
        && php_zend_type_core::ptr_is_present((*self_0).skip_functions.is_null())
    {
        let mut p: *mut *const ::core::ffi::c_char = (*self_0).skip_functions;
        while php_zend_type_core::ptr_is_present((*p).is_null()) {
            if *p == func_name {
                zend_stack_push(
                    &raw mut (*self_0).call_stack,
                    &raw const mysqlnd_debug_empty_string as *const ::core::ffi::c_void,
                );
                if php_zend_type_core::flags_any_set((*self_0).flags, MYSQLND_DEBUG_PROFILE_CALLS as ::core::ffi::c_uint) {
                    let mut some_time: uint64_t = 0 as uint64_t;
                    zend_stack_push(
                        &raw mut (*self_0).call_time_stack,
                        &raw mut some_time as *const ::core::ffi::c_void,
                    );
                }
                return php_zend_type_core::value_is_nonzero(FALSE);
            }
            p = p.offset(1);
        }
    }
    zend_stack_push(
        &raw mut (*self_0).call_stack,
        &raw const func_name as *const ::core::ffi::c_void,
    );
    if php_zend_type_core::flags_any_set((*self_0).flags, MYSQLND_DEBUG_PROFILE_CALLS as ::core::ffi::c_uint) {
        let mut some_time_0: uint64_t = 0 as uint64_t;
        zend_stack_push(
            &raw mut (*self_0).call_time_stack,
            &raw mut some_time_0 as *const ::core::ffi::c_void,
        );
    }
    if zend_hash_num_elements(&raw mut (*self_0).not_filtered_functions) != 0
        && 0 as ::core::ffi::c_int
            == zend_hash_str_exists(
                &raw mut (*self_0).not_filtered_functions,
                func_name,
                strlen(func_name),
            ) as ::core::ffi::c_int
    {
        return php_zend_type_core::value_is_nonzero(FALSE);
    }
    (*(*self_0).m).log_va.expect("non-null function pointer")(
        self_0,
        line,
        file,
        (zend_stack_count(&raw mut (*self_0).call_stack) - 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b">%s\0" as *const u8 as *const ::core::ffi::c_char,
        func_name,
    );
    return php_zend_type_core::value_is_nonzero(TRUE);
}
pub const PROFILE_UNDERPERFORM_THRESHOLD: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
unsafe extern "C" fn mysqlnd_mysqlnd_debug_func_leave_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mut line: ::core::ffi::c_uint,
    file: *const ::core::ffi::c_char,
    mut call_time: uint64_t,
) -> enum_func_status {
    let mut func_name: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut parent_non_own_time_ptr: *mut uint64_t = ::core::ptr::null_mut::<uint64_t>();
    let mut mine_non_own_time_ptr: *mut uint64_t = ::core::ptr::null_mut::<uint64_t>();
    let mut mine_non_own_time: uint64_t = 0 as uint64_t;
    let mut profile_calls: bool =
        if php_zend_type_core::flags_any_set((*self_0).flags, MYSQLND_DEBUG_PROFILE_CALLS as ::core::ffi::c_uint) {
            TRUE
        } else {
            FALSE
        } != 0;
    if php_zend_type_core::flags_are_clear((*self_0).flags, MYSQLND_DEBUG_DUMP_TRACE as ::core::ffi::c_uint)
        || php_zend_type_core::ptr_is_absent((*self_0).file_name.is_null())
    {
        return PASS;
    }
    if zend_stack_count(&raw mut (*self_0).call_stack) as uint32_t
        >= (*self_0).nest_level_limit as uint32_t
    {
        return PASS;
    }
    func_name = zend_stack_top(&raw mut (*self_0).call_stack) as *mut *mut ::core::ffi::c_char;
    if profile_calls {
        mine_non_own_time_ptr = zend_stack_top(&raw mut (*self_0).call_time_stack) as *mut uint64_t;
        mine_non_own_time = *mine_non_own_time_ptr;
        zend_stack_del_top(&raw mut (*self_0).call_time_stack);
    }
    if !(*(*func_name).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\0' as i32)
    {
        if zend_hash_num_elements(&raw mut (*self_0).not_filtered_functions) == 0
            || 1 as ::core::ffi::c_int
                == zend_hash_str_exists(
                    &raw mut (*self_0).not_filtered_functions,
                    *func_name,
                    strlen(*func_name),
                ) as ::core::ffi::c_int
        {
            if FALSE == profile_calls as ::core::ffi::c_int {
                (*(*self_0).m).log_va.expect("non-null function pointer")(
                    self_0,
                    line,
                    file,
                    (zend_stack_count(&raw mut (*self_0).call_stack) - 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"<%s\0" as *const u8 as *const ::core::ffi::c_char,
                    *func_name,
                );
            } else {
                let mut f_profile_stack: st_mysqlnd_dbg_function_profile =
                    st_mysqlnd_dbg_function_profile {
                        calls: 0 as uint64_t,
                        min_own: 0,
                        max_own: 0,
                        avg_own: 0,
                        own_underporm_calls: 0,
                        min_in_calls: 0,
                        max_in_calls: 0,
                        avg_in_calls: 0,
                        in_calls_underporm_calls: 0,
                        min_total: 0,
                        max_total: 0,
                        avg_total: 0,
                        total_underporm_calls: 0,
                    };
                let mut f_profile: *mut st_mysqlnd_dbg_function_profile =
                    ::core::ptr::null_mut::<st_mysqlnd_dbg_function_profile>();
                let mut own_time: uint64_t = call_time.wrapping_sub(mine_non_own_time);
                let mut func_name_len: uint32_t = strlen(*func_name) as uint32_t;
                (*(*self_0).m).log_va.expect("non-null function pointer")(
                    self_0,
                    line,
                    file,
                    (zend_stack_count(&raw mut (*self_0).call_stack) - 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"<%s (total=%u own=%u in_calls=%u)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *func_name,
                    call_time as ::core::ffi::c_uint,
                    own_time as ::core::ffi::c_uint,
                    mine_non_own_time as ::core::ffi::c_uint,
                );
                f_profile = zend_hash_str_find_ptr(
                    &raw mut (*self_0).function_profiles,
                    *func_name,
                    func_name_len as size_t,
                ) as *mut st_mysqlnd_dbg_function_profile;
                if php_zend_type_core::ptr_is_present(f_profile.is_null()) {
                    if php_zend_type_core::ptr_is_present(f_profile.is_null()) {
                        if mine_non_own_time < (*f_profile).min_in_calls {
                            (*f_profile).min_in_calls = mine_non_own_time;
                        } else if mine_non_own_time > (*f_profile).max_in_calls {
                            (*f_profile).max_in_calls = mine_non_own_time;
                        }
                        (*f_profile).avg_in_calls = (*f_profile)
                            .avg_in_calls
                            .wrapping_mul((*f_profile).calls)
                            .wrapping_add(mine_non_own_time)
                            .wrapping_div((*f_profile).calls.wrapping_add(1 as uint64_t));
                        if own_time < (*f_profile).min_own {
                            (*f_profile).min_own = own_time;
                        } else if own_time > (*f_profile).max_own {
                            (*f_profile).max_own = own_time;
                        }
                        (*f_profile).avg_own = (*f_profile)
                            .avg_own
                            .wrapping_mul((*f_profile).calls)
                            .wrapping_add(own_time)
                            .wrapping_div((*f_profile).calls.wrapping_add(1 as uint64_t));
                        if call_time < (*f_profile).min_total {
                            (*f_profile).min_total = call_time;
                        } else if call_time > (*f_profile).max_total {
                            (*f_profile).max_total = call_time;
                        }
                        (*f_profile).avg_total = (*f_profile)
                            .avg_total
                            .wrapping_mul((*f_profile).calls)
                            .wrapping_add(call_time)
                            .wrapping_div((*f_profile).calls.wrapping_add(1 as uint64_t));
                        (*f_profile).calls = (*f_profile).calls.wrapping_add(1);
                        if (*f_profile).calls > PROFILE_UNDERPERFORM_THRESHOLD as uint64_t {
                            if (*f_profile).avg_in_calls < mine_non_own_time {
                                (*f_profile).in_calls_underporm_calls =
                                    (*f_profile).in_calls_underporm_calls.wrapping_add(1);
                            }
                            if (*f_profile).avg_own < own_time {
                                (*f_profile).own_underporm_calls =
                                    (*f_profile).own_underporm_calls.wrapping_add(1);
                            }
                            if (*f_profile).avg_total < call_time {
                                (*f_profile).total_underporm_calls =
                                    (*f_profile).total_underporm_calls.wrapping_add(1);
                            }
                        }
                    }
                } else {
                    f_profile = &raw mut f_profile_stack;
                    (*f_profile).avg_in_calls = mine_non_own_time;
                    (*f_profile).max_in_calls = (*f_profile).avg_in_calls;
                    (*f_profile).min_in_calls = (*f_profile).max_in_calls;
                    (*f_profile).avg_total = call_time;
                    (*f_profile).max_total = (*f_profile).avg_total;
                    (*f_profile).min_total = (*f_profile).max_total;
                    (*f_profile).avg_own = own_time;
                    (*f_profile).max_own = (*f_profile).avg_own;
                    (*f_profile).min_own = (*f_profile).max_own;
                    (*f_profile).calls = 1 as uint64_t;
                    zend_hash_str_add_mem(
                        &raw mut (*self_0).function_profiles,
                        *func_name,
                        func_name_len as size_t,
                        f_profile as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<st_mysqlnd_dbg_function_profile>() as size_t,
                    );
                }
                if php_zend_type_core::value_is_nonzero(zend_stack_count(&raw mut (*self_0).call_time_stack) as uint32_t) {
                    let mut parent_non_own_time: uint64_t = 0 as uint64_t;
                    parent_non_own_time_ptr =
                        zend_stack_top(&raw mut (*self_0).call_time_stack) as *mut uint64_t;
                    parent_non_own_time = *parent_non_own_time_ptr;
                    parent_non_own_time = parent_non_own_time.wrapping_add(call_time);
                    zend_stack_del_top(&raw mut (*self_0).call_time_stack);
                    zend_stack_push(
                        &raw mut (*self_0).call_time_stack,
                        &raw mut parent_non_own_time as *const ::core::ffi::c_void,
                    );
                }
            }
        }
    }
    zend_stack_del_top(&raw mut (*self_0).call_stack);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_close_pub(
    mut self_0: *mut MYSQLND_DEBUG,
) -> enum_func_status {
    if php_zend_type_core::ptr_is_present((*self_0).stream.is_null()) {
        if php_zend_type_core::flags_are_clear((*self_0).flags, MYSQLND_DEBUG_FLUSH as ::core::ffi::c_uint)
            && php_zend_type_core::flags_any_set((*self_0).flags, MYSQLND_DEBUG_PROFILE_CALLS as ::core::ffi::c_uint)
        {
            let mut f_profile: *mut st_mysqlnd_dbg_function_profile =
                ::core::ptr::null_mut::<st_mysqlnd_dbg_function_profile>();
            let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            (*(*self_0).m).log_va.expect("non-null function pointer")(
                self_0,
                411 as ::core::ffi::c_uint,
                b"/home/hatch/workspace/php-src/ext/mysqlnd/mysqlnd_debug.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_uint,
                b"info : \0" as *const u8 as *const ::core::ffi::c_char,
                b"number of functions: %d\0" as *const u8 as *const ::core::ffi::c_char,
                zend_hash_num_elements(&raw mut (*self_0).function_profiles),
            );
            let mut __ht: *const HashTable = &raw mut (*self_0).function_profiles;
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
                    string_key = (*_p).key as *mut zend_string;
                    f_profile = (*_z).value.ptr as *mut st_mysqlnd_dbg_function_profile;
                    (*(*self_0).m)
                        .log_va
                        .expect(
                            "non-null function pointer",
                        )(
                        self_0,
                        414 as ::core::ffi::c_uint,
                        b"/home/hatch/workspace/php-src/ext/mysqlnd/mysqlnd_debug.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                        b"info : \0" as *const u8 as *const ::core::ffi::c_char,
                        b"%-40s\tcalls=%5lu  own_slow=%5lu  in_calls_slow=%5lu  total_slow=%5lu   min_own=%5lu  max_own=%7lu  avg_own=%7lu      min_in_calls=%5lu  max_in_calls=%7lu  avg_in_calls=%7lu   min_total=%5lu  max_total=%7lu  avg_total=%7lu\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*string_key).val as *mut ::core::ffi::c_char,
                        (*f_profile).calls,
                        (*f_profile).own_underporm_calls,
                        (*f_profile).in_calls_underporm_calls,
                        (*f_profile).total_underporm_calls,
                        (*f_profile).min_own,
                        (*f_profile).max_own,
                        (*f_profile).avg_own,
                        (*f_profile).min_in_calls,
                        (*f_profile).max_in_calls,
                        (*f_profile).avg_in_calls,
                        (*f_profile).min_total,
                        (*f_profile).max_total,
                        (*f_profile).avg_total,
                    );
                }
                _p = _p.offset(1);
            }
        }
        _php_stream_free((*self_0).stream, PHP_STREAM_FREE_CLOSE);
        (*self_0).stream = ::core::ptr::null_mut::<php_stream>();
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_free_pub(
    mut self_0: *mut MYSQLND_DEBUG,
) -> enum_func_status {
    if php_zend_type_core::ptr_is_present((*self_0).file_name.is_null())
        && (*self_0).file_name != mysqlnd_debug_default_trace_file as *mut ::core::ffi::c_char
    {
        _efree((*self_0).file_name as *mut ::core::ffi::c_void);
        (*self_0).file_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    zend_stack_destroy(&raw mut (*self_0).call_stack);
    zend_stack_destroy(&raw mut (*self_0).call_time_stack);
    zend_hash_destroy(&raw mut (*self_0).not_filtered_functions);
    zend_hash_destroy(&raw mut (*self_0).function_profiles);
    free(self_0 as *mut ::core::ffi::c_void);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_debug_set_mode_pub(
    mut self_0: *mut MYSQLND_DEBUG,
    mode: *const ::core::ffi::c_char,
) {
    let mut mode_len: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut state: mysqlnd_debug_parser_state = PARSER_WAIT_MODIFIER;
    mode_len = (if php_zend_type_core::ptr_is_present(mode.is_null()) {
        strlen(mode)
    } else {
        0 as size_t
    }) as ::core::ffi::c_uint;
    (*self_0).flags = 0 as ::core::ffi::c_uint;
    (*self_0).nest_level_limit = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present((*self_0).file_name.is_null())
        && (*self_0).file_name != mysqlnd_debug_default_trace_file as *mut ::core::ffi::c_char
    {
        _efree((*self_0).file_name as *mut ::core::ffi::c_void);
        (*self_0).file_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if zend_hash_num_elements(&raw mut (*self_0).not_filtered_functions) != 0 {
        zend_hash_destroy(&raw mut (*self_0).not_filtered_functions);
        _zend_hash_init(
            &raw mut (*self_0).not_filtered_functions,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < mode_len {
        let mut current_block_94: u64;
        match *mode.offset(i as isize) as ::core::ffi::c_int {
            79 | 65 => {
                (*self_0).flags |= MYSQLND_DEBUG_FLUSH as ::core::ffi::c_uint;
                current_block_94 = 12531121913679885368;
            }
            97 | 111 => {
                current_block_94 = 12531121913679885368;
            }
            58 => {
                if state as ::core::ffi::c_uint
                    != PARSER_WAIT_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Consecutive semicolons at position %u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        i,
                    );
                }
                state = PARSER_WAIT_MODIFIER;
                current_block_94 = 11995618668192240200;
            }
            102 => {
                if i.wrapping_add(1 as ::core::ffi::c_uint) < mode_len
                    && *mode.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int
                        == ',' as i32
                {
                    let mut j_0: ::core::ffi::c_uint = i.wrapping_add(2 as ::core::ffi::c_uint);
                    i = i.wrapping_add(1);
                    while j_0 < mode_len {
                        if *mode.offset(j_0 as isize) as ::core::ffi::c_int == ':' as i32 {
                            if j_0.wrapping_add(1 as ::core::ffi::c_uint) < mode_len
                                && *mode.offset(j_0.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                                    as ::core::ffi::c_int
                                    == ':' as i32
                            {
                                j_0 = j_0.wrapping_add(2 as ::core::ffi::c_uint);
                                continue;
                            }
                        }
                        if *mode.offset(j_0 as isize) as ::core::ffi::c_int == ',' as i32
                            || *mode.offset(j_0 as isize) as ::core::ffi::c_int == ':' as i32
                        {
                            if j_0 > i.wrapping_add(2 as ::core::ffi::c_uint) {
                                let mut func_name: [::core::ffi::c_char; 1024] = [0; 1024];
                                let mut func_name_len: ::core::ffi::c_uint =
                                    (if (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        < j_0.wrapping_sub(i).wrapping_sub(1 as ::core::ffi::c_uint)
                                            as usize
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                    } else {
                                        j_0.wrapping_sub(i).wrapping_sub(1 as ::core::ffi::c_uint)
                                            as usize
                                    }) as ::core::ffi::c_uint;
                                memcpy(
                                    &raw mut func_name as *mut ::core::ffi::c_char
                                        as *mut ::core::ffi::c_void,
                                    mode.offset(i as isize)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *const ::core::ffi::c_void,
                                    func_name_len as size_t,
                                );
                                func_name[func_name_len as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                                zend_hash_str_add_empty_element(
                                    &raw mut (*self_0).not_filtered_functions,
                                    &raw mut func_name as *mut ::core::ffi::c_char,
                                    func_name_len as size_t,
                                );
                                i = j_0;
                            }
                            if *mode.offset(j_0 as isize) as ::core::ffi::c_int == ':' as i32 {
                                break;
                            }
                        }
                        j_0 = j_0.wrapping_add(1);
                    }
                    i = j_0;
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Expected list of functions for '%c' found none\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *mode.offset(i as isize) as ::core::ffi::c_int,
                    );
                }
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            68 | 100 | 103 | 112 => {
                if i.wrapping_add(1 as ::core::ffi::c_uint) < mode_len
                    && *mode.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int
                        == ',' as i32
                {
                    i = i.wrapping_add(2 as ::core::ffi::c_uint);
                    while i < mode_len {
                        if *mode.offset(i as isize) as ::core::ffi::c_int == ':' as i32 {
                            break;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            70 => {
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_FILE as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            105 => {
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_PID as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            76 => {
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_LINE as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            110 => {
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_LEVEL as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            116 => {
                if *mode.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                    as ::core::ffi::c_int
                    == ',' as i32
                {
                    let mut j_1: ::core::ffi::c_uint = i.wrapping_add(2 as ::core::ffi::c_uint);
                    while j_1 < mode_len {
                        if *mode.offset(j_1 as isize) as ::core::ffi::c_int == ':' as i32 {
                            break;
                        }
                        j_1 = j_1.wrapping_add(1);
                    }
                    if j_1 > i.wrapping_add(2 as ::core::ffi::c_uint) {
                        let mut value_str: *mut ::core::ffi::c_char = _estrndup(
                            mode.offset(i as isize)
                                .offset(2 as ::core::ffi::c_int as isize),
                            j_1.wrapping_sub(i).wrapping_sub(2 as ::core::ffi::c_uint) as size_t,
                        );
                        (*self_0).nest_level_limit = atoi(value_str) as ::core::ffi::c_uint;
                        _efree(value_str as *mut ::core::ffi::c_void);
                    }
                    i = j_1;
                } else {
                    (*self_0).nest_level_limit = 200 as ::core::ffi::c_uint;
                }
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_TRACE as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            84 => {
                (*self_0).flags |= MYSQLND_DEBUG_DUMP_TIME as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            78 | 80 | 114 | 83 => {
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            109 => {
                (*self_0).flags |= MYSQLND_DEBUG_TRACE_MEMORY_CALLS as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            120 => {
                (*self_0).flags |= MYSQLND_DEBUG_PROFILE_CALLS as ::core::ffi::c_uint;
                state = PARSER_WAIT_COLON;
                current_block_94 = 11995618668192240200;
            }
            _ => {
                if state as ::core::ffi::c_uint
                    == PARSER_WAIT_MODIFIER as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Unrecognized format '%c'\0" as *const u8 as *const ::core::ffi::c_char,
                        *mode.offset(i as isize) as ::core::ffi::c_int,
                    );
                    if i.wrapping_add(1 as ::core::ffi::c_uint) < mode_len
                        && *mode.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                            as ::core::ffi::c_int
                            == ',' as i32
                    {
                        i = i.wrapping_add(2 as ::core::ffi::c_uint);
                        while i < mode_len {
                            if *mode.offset(i as isize) as ::core::ffi::c_int == ':' as i32 {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    state = PARSER_WAIT_COLON;
                } else if state as ::core::ffi::c_uint
                    == PARSER_WAIT_COLON as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Colon expected, '%c' found\0" as *const u8 as *const ::core::ffi::c_char,
                        *mode.offset(i as isize) as ::core::ffi::c_int,
                    );
                }
                current_block_94 = 11995618668192240200;
            }
        }
        match current_block_94 {
            12531121913679885368 => {
                if *mode.offset(i as isize) as ::core::ffi::c_int == 'a' as i32
                    || *mode.offset(i as isize) as ::core::ffi::c_int == 'A' as i32
                {
                    (*self_0).flags |= MYSQLND_DEBUG_APPEND as ::core::ffi::c_uint;
                }
                if i.wrapping_add(1 as ::core::ffi::c_uint) < mode_len
                    && *mode.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int
                        == ',' as i32
                {
                    let mut j: ::core::ffi::c_uint = i.wrapping_add(2 as ::core::ffi::c_uint);
                    while j < mode_len {
                        if *mode.offset(j as isize) as ::core::ffi::c_int == ':' as i32 {
                            break;
                        }
                        j = j.wrapping_add(1);
                    }
                    if j > i.wrapping_add(2 as ::core::ffi::c_uint) {
                        (*self_0).file_name = _estrndup(
                            mode.offset(i as isize)
                                .offset(2 as ::core::ffi::c_int as isize),
                            j.wrapping_sub(i).wrapping_sub(2 as ::core::ffi::c_uint) as size_t,
                        );
                    }
                    i = j;
                } else if php_zend_type_core::ptr_is_absent((*self_0).file_name.is_null()) {
                    (*self_0).file_name =
                        mysqlnd_debug_default_trace_file as *mut ::core::ffi::c_char;
                }
                state = PARSER_WAIT_COLON;
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub static mut mysqlnd_mysqlnd_debug_methods: st_mysqlnd_debug_methods = unsafe {
    st_mysqlnd_debug_methods {
        open: Some(
            mysqlnd_mysqlnd_debug_open_pub
                as unsafe extern "C" fn(*mut MYSQLND_DEBUG, bool) -> enum_func_status,
        ),
        set_mode: Some(
            mysqlnd_mysqlnd_debug_set_mode_pub
                as unsafe extern "C" fn(*mut MYSQLND_DEBUG, *const ::core::ffi::c_char) -> (),
        ),
        log: Some(
            mysqlnd_mysqlnd_debug_log_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_DEBUG,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> enum_func_status,
        ),
        log_va: Some(
            mysqlnd_mysqlnd_debug_log_va_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_DEBUG,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ...
                ) -> enum_func_status,
        ),
        func_enter: Some(
            mysqlnd_mysqlnd_debug_func_enter_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_DEBUG,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                ) -> bool,
        ),
        func_leave: Some(
            mysqlnd_mysqlnd_debug_func_leave_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_DEBUG,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    uint64_t,
                ) -> enum_func_status,
        ),
        close: Some(
            mysqlnd_mysqlnd_debug_close_pub
                as unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status,
        ),
        free_handle: Some(
            mysqlnd_mysqlnd_debug_free_pub
                as unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status,
        ),
    }
};
unsafe extern "C" fn free_ptr(mut zv: *mut zval) {
    _efree((*zv).value.ptr);
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_debug_init(
    mut skip_functions: *mut *const ::core::ffi::c_char,
) -> *mut MYSQLND_DEBUG {
    let mut ret: *mut MYSQLND_DEBUG = calloc(
        1 as size_t,
        ::core::mem::size_of::<MYSQLND_DEBUG>() as size_t,
    ) as *mut MYSQLND_DEBUG;
    (*ret).nest_level_limit = 0 as ::core::ffi::c_uint;
    (*ret).pid = getpid() as ::core::ffi::c_int;
    zend_stack_init(
        &raw mut (*ret).call_stack,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ::core::ffi::c_int,
    );
    zend_stack_init(
        &raw mut (*ret).call_time_stack,
        ::core::mem::size_of::<uint64_t>() as ::core::ffi::c_int,
    );
    _zend_hash_init(
        &raw mut (*ret).not_filtered_functions,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut (*ret).function_profiles,
        0 as uint32_t,
        Some(free_ptr as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    (*ret).m = &raw mut mysqlnd_mysqlnd_debug_methods;
    (*ret).skip_functions = skip_functions as *mut *const ::core::ffi::c_char;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_debug(mut mode: *const ::core::ffi::c_char) {}
static mut mysqlnd_plugin_trace_log_plugin: st_mysqlnd_plugin_trace_log = unsafe {
    st_mysqlnd_plugin_trace_log {
        plugin_header: st_mysqlnd_plugin_header {
            plugin_api_version: MYSQLND_PLUGIN_API_VERSION as ::core::ffi::c_uint,
            plugin_name: b"debug_trace\0" as *const u8 as *const ::core::ffi::c_char,
            plugin_version: MYSQLND_VERSION_ID as zend_ulong,
            plugin_string_version: b"mysqlnd 8.5.14-dev\0" as *const u8
                as *const ::core::ffi::c_char,
            plugin_license: b"PHP License 3.01\0" as *const u8
                as *const ::core::ffi::c_char,
            plugin_author: b"Andrey Hristov <andrey@php.net>,  Ulf Wendel <uw@php.net>, Georg Richter <georg@php.net>\0"
                as *const u8 as *const ::core::ffi::c_char,
            plugin_stats: C2RustUnnamed_16 {
                values: ::core::ptr::null::<MYSQLND_STATS>() as *mut MYSQLND_STATS,
                names: ::core::ptr::null::<MYSQLND_STRING>(),
            },
            m: C2RustUnnamed_15 {
                plugin_shutdown: None,
            },
        },
        methods: C2RustUnnamed_17 {
            trace_instance_init: Some(
                mysqlnd_debug_init
                    as unsafe extern "C" fn(
                        *mut *const ::core::ffi::c_char,
                    ) -> *mut MYSQLND_DEBUG,
            ),
        },
    }
};
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_debug_trace_plugin_register() {
    mysqlnd_plugin_register_ex(
        &raw mut mysqlnd_plugin_trace_log_plugin as *mut st_mysqlnd_plugin_header,
    );
}
pub const PHP_VERSION_ID: ::core::ffi::c_int = 80514 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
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
