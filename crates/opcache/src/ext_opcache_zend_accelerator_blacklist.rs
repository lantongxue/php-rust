extern "C" {










    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn zend_dirname(path: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    fn zend_strndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn expand_filepath_ex(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
        relative_to: *const ::core::ffi::c_char,
        relative_to_len: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_accel_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_accel_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    #[link_name = "pcre2_code_free_8"]
    fn php_pcre2_code_free(_: *mut pcre2_code_8);
    #[link_name = "pcre2_get_error_message_8"]
    fn php_pcre2_get_error_message(
        _: ::core::ffi::c_int,
        _: *mut PCRE2_UCHAR8,
        _: size_t,
    ) -> ::core::ffi::c_int;
    #[link_name = "pcre2_compile_8"]
    fn php_pcre2_compile(
        _: PCRE2_SPTR8,
        _: size_t,
        _: uint32_t,
        _: *mut ::core::ffi::c_int,
        _: *mut size_t,
        _: *mut pcre2_compile_context_8,
    ) -> *mut pcre2_code_8;
    #[link_name = "pcre2_jit_compile_8"]
    fn php_pcre2_jit_compile(_: *mut pcre2_code_8, _: uint32_t) -> ::core::ffi::c_int;
    #[link_name = "pcre2_match_8"]
    fn php_pcre2_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    fn php_glob(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut php_glob_t,
    ) -> ::core::ffi::c_int;
    fn php_globfree(_: *mut php_glob_t);
    fn php_pcre_mctx() -> *mut pcre2_match_context_8;
    fn php_pcre_cctx() -> *mut pcre2_compile_context_8;
    fn php_pcre_create_match_data(_: uint32_t, _: *mut pcre2_code_8) -> *mut pcre2_match_data_8;
    fn php_pcre_free_match_data(_: *mut pcre2_match_data_8);
    static mut pcre_globals: zend_pcre_globals;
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
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_regexp_list {
    pub re: *mut pcre2_code_8,
    pub next: *mut zend_regexp_list,
}
pub type zend_regexp_list = _zend_regexp_list;
pub type pcre2_code_8 = pcre2_real_code_8;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist_entry {
    pub path: *mut ::core::ffi::c_char,
    pub path_length: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
}
pub type zend_blacklist_entry = _zend_blacklist_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist {
    pub entries: *mut zend_blacklist_entry,
    pub size: ::core::ffi::c_int,
    pub pos: ::core::ffi::c_int,
    pub regexp_list: *mut zend_regexp_list,
}
pub type zend_blacklist = _zend_blacklist;
pub type blacklist_apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zend_blacklist_entry, *mut zval) -> ::core::ffi::c_int>;
pub type PCRE2_UCHAR8 = uint8_t;
pub type zend_pcre_globals = _zend_pcre_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_pcre_globals {
    pub pcre_cache: HashTable,
    pub backtrack_limit: zend_long,
    pub recursion_limit: zend_long,
    pub jit: bool,
    pub error_code: php_pcre_error_code,
    pub unmatched_null_pair: zval,
    pub unmatched_empty_pair: zval,
    pub gctx_zmm: *mut pcre2_general_context_8,
}
pub type pcre2_general_context_8 = pcre2_real_general_context_8;
pub type php_pcre_error_code = ::core::ffi::c_uint;
pub const PHP_PCRE_JIT_STACKLIMIT_ERROR: php_pcre_error_code = 6;
pub const PHP_PCRE_BAD_UTF8_OFFSET_ERROR: php_pcre_error_code = 5;
pub const PHP_PCRE_BAD_UTF8_ERROR: php_pcre_error_code = 4;
pub const PHP_PCRE_RECURSION_LIMIT_ERROR: php_pcre_error_code = 3;
pub const PHP_PCRE_BACKTRACK_LIMIT_ERROR: php_pcre_error_code = 2;
pub const PHP_PCRE_INTERNAL_ERROR: php_pcre_error_code = 1;
pub const PHP_PCRE_NO_ERROR: php_pcre_error_code = 0;
pub type pcre2_compile_context_8 = pcre2_real_compile_context_8;
pub type PCRE2_SPTR8 = *const PCRE2_UCHAR8;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_glob_t {
    pub gl_pathc: size_t,
    pub gl_matchc: size_t,
    pub gl_offs: size_t,
    pub gl_flags: ::core::ffi::c_int,
    pub gl_pathv: *mut *mut ::core::ffi::c_char,
    pub gl_statv: *mut *mut zend_stat_t,
    pub gl_errfunc: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub gl_closedir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub gl_readdir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent>,
    pub gl_opendir:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_void>,
    pub gl_lstat: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, *mut zend_stat_t) -> ::core::ffi::c_int,
    >,
    pub gl_stat: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, *mut zend_stat_t) -> ::core::ffi::c_int,
    >,
}
pub type pcre2_match_data_8 = pcre2_real_match_data_8;
pub type pcre2_match_context_8 = pcre2_real_match_context_8;
pub const ACCEL_LOG_FATAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ACCEL_LOG_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ACCEL_LOG_WARNING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ACCEL_LOG_DEBUG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_BLACKLIST_BLOCK_SIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
#[no_mangle]
pub static mut accel_blacklist: zend_blacklist = _zend_blacklist {
    entries: ::core::ptr::null::<zend_blacklist_entry>() as *mut zend_blacklist_entry,
    size: 0,
    pos: 0,
    regexp_list: ::core::ptr::null::<zend_regexp_list>() as *mut zend_regexp_list,
};
#[no_mangle]
pub unsafe extern "C" fn zend_accel_blacklist_init(mut blacklist: *mut zend_blacklist) {
    (*blacklist).pos = 0 as ::core::ffi::c_int;
    (*blacklist).size = ZEND_BLACKLIST_BLOCK_SIZE;
    if php_zend_type_core::ptr_is_present((*blacklist).entries.is_null()) {
        zend_accel_blacklist_shutdown(blacklist);
    }
    (*blacklist).entries = calloc(
        (*blacklist).size as size_t,
        ::core::mem::size_of::<zend_blacklist_entry>() as size_t,
    ) as *mut zend_blacklist_entry;
    if php_zend_type_core::ptr_is_absent((*blacklist).entries.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Blacklist initialization: no memory\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*blacklist).regexp_list = ::core::ptr::null_mut::<zend_regexp_list>();
}
unsafe extern "C" fn blacklist_report_regexp_error(
    mut pcre_error: *const ::core::ffi::c_char,
    mut pcre_error_offset: ::core::ffi::c_int,
) {
    zend_accel_error_noreturn(
        ACCEL_LOG_ERROR,
        b"Blacklist compilation failed (offset: %d), %s\n\0" as *const u8
            as *const ::core::ffi::c_char,
        pcre_error_offset,
        pcre_error,
    );
}
unsafe extern "C" fn zend_accel_blacklist_update_regexp(mut blacklist: *mut zend_blacklist) {
    let mut pcre_error: [PCRE2_UCHAR8; 128] = [0; 128];
    let mut i: ::core::ffi::c_int = 0;
    let mut errnumber: ::core::ffi::c_int = 0;
    let mut pcre_error_offset: size_t = 0;
    let mut regexp_list_it: *mut *mut zend_regexp_list =
        ::core::ptr::null_mut::<*mut zend_regexp_list>();
    let mut it: *mut zend_regexp_list = ::core::ptr::null_mut::<zend_regexp_list>();
    let mut regexp: [::core::ffi::c_char; 12288] = [0; 12288];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut backtrack: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cctx: *mut pcre2_compile_context_8 = php_pcre_cctx();
    if (*blacklist).pos == 0 as ::core::ffi::c_int {
        return;
    }
    regexp_list_it = &raw mut (*blacklist).regexp_list;
    regexp[0 as ::core::ffi::c_int as usize] = '^' as i32 as ::core::ffi::c_char;
    regexp[1 as ::core::ffi::c_int as usize] = '(' as i32 as ::core::ffi::c_char;
    p = (&raw mut regexp as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize);
    end = (&raw mut regexp as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 12288]>() as usize as isize)
        .offset(-(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize as isize));
    i = 0 as ::core::ffi::c_int;
    while i < (*blacklist).pos {
        c = (*(*blacklist).entries.offset(i as isize)).path;
        if p.offset((*(*blacklist).entries.offset(i as isize)).path_length as isize) < end {
            while php_zend_type_core::value_is_nonzero(*c as ::core::ffi::c_int) && p < end {
                let mut current_block_32: u64;
                match *c as ::core::ffi::c_int {
                    63 => {
                        c = c.offset(1);
                        *p.offset(0 as ::core::ffi::c_int as isize) =
                            '[' as i32 as ::core::ffi::c_char;
                        *p.offset(1 as ::core::ffi::c_int as isize) =
                            '^' as i32 as ::core::ffi::c_char;
                        *p.offset(2 as ::core::ffi::c_int as isize) =
                            '/' as i32 as ::core::ffi::c_char;
                        *p.offset(3 as ::core::ffi::c_int as isize) =
                            ']' as i32 as ::core::ffi::c_char;
                        p = p.offset(4 as ::core::ffi::c_int as isize);
                        current_block_32 = 1118134448028020070;
                    }
                    42 => {
                        c = c.offset(1);
                        if *c as ::core::ffi::c_int == '*' as i32 {
                            c = c.offset(1);
                            *p.offset(0 as ::core::ffi::c_int as isize) =
                                '.' as i32 as ::core::ffi::c_char;
                            *p.offset(1 as ::core::ffi::c_int as isize) =
                                '*' as i32 as ::core::ffi::c_char;
                            p = p.offset(2 as ::core::ffi::c_int as isize);
                        } else {
                            *p.offset(0 as ::core::ffi::c_int as isize) =
                                '[' as i32 as ::core::ffi::c_char;
                            *p.offset(1 as ::core::ffi::c_int as isize) =
                                '^' as i32 as ::core::ffi::c_char;
                            *p.offset(2 as ::core::ffi::c_int as isize) =
                                '/' as i32 as ::core::ffi::c_char;
                            *p.offset(3 as ::core::ffi::c_int as isize) =
                                ']' as i32 as ::core::ffi::c_char;
                            *p.offset(4 as ::core::ffi::c_int as isize) =
                                '*' as i32 as ::core::ffi::c_char;
                            p = p.offset(5 as ::core::ffi::c_int as isize);
                        }
                        current_block_32 = 1118134448028020070;
                    }
                    94 | 46 | 91 | 93 | 36 | 40 | 41 | 124 | 43 | 123 | 125 | 92 => {
                        let fresh0 = p;
                        p = p.offset(1);
                        *fresh0 = '\\' as i32 as ::core::ffi::c_char;
                        current_block_32 = 17074444416827663463;
                    }
                    _ => {
                        current_block_32 = 17074444416827663463;
                    }
                }
                match current_block_32 {
                    17074444416827663463 => {
                        let fresh1 = c;
                        c = c.offset(1);
                        let fresh2 = p;
                        p = p.offset(1);
                        *fresh2 = *fresh1;
                    }
                    _ => {}
                }
            }
        }
        if *c as ::core::ffi::c_int != 0 || i == (*blacklist).pos - 1 as ::core::ffi::c_int {
            if *c != 0 {
                if php_zend_type_core::ptr_is_absent(backtrack.is_null()) {
                    zend_accel_error_noreturn(
                        ACCEL_LOG_ERROR,
                        b"Too long blacklist entry\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                p = backtrack;
            } else {
                i += 1;
            }
            let fresh3 = p;
            p = p.offset(1);
            *fresh3 = ')' as i32 as ::core::ffi::c_char;
            it = malloc(::core::mem::size_of::<zend_regexp_list>() as size_t)
                as *mut zend_regexp_list;
            if php_zend_type_core::ptr_is_absent(it.is_null()) {
                zend_accel_error_noreturn(
                    ACCEL_LOG_ERROR,
                    b"malloc() failed\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*it).next = ::core::ptr::null_mut::<zend_regexp_list>();
            (*it).re = php_pcre2_compile(
                &raw mut regexp as *mut ::core::ffi::c_char as PCRE2_SPTR8,
                p.offset_from(&raw mut regexp as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t,
                PCRE2_NO_AUTO_CAPTURE as uint32_t,
                &raw mut errnumber,
                &raw mut pcre_error_offset,
                cctx,
            );
            if php_zend_type_core::ptr_is_absent((*it).re.is_null()) {
                free(it as *mut ::core::ffi::c_void);
                php_pcre2_get_error_message(
                    errnumber,
                    &raw mut pcre_error as *mut PCRE2_UCHAR8,
                    ::core::mem::size_of::<[PCRE2_UCHAR8; 128]>() as size_t,
                );
                blacklist_report_regexp_error(
                    &raw mut pcre_error as *mut PCRE2_UCHAR8 as *mut ::core::ffi::c_char,
                    pcre_error_offset as ::core::ffi::c_int,
                );
                return;
            }
            if pcre_globals.jit {
                if 0 as ::core::ffi::c_int
                    > php_pcre2_jit_compile((*it).re, PCRE2_JIT_COMPLETE as uint32_t)
                {
                    php_pcre2_get_error_message(
                        errnumber,
                        &raw mut pcre_error as *mut PCRE2_UCHAR8,
                        ::core::mem::size_of::<[PCRE2_UCHAR8; 128]>() as size_t,
                    );
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Blacklist JIT compilation failed, %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut pcre_error as *mut PCRE2_UCHAR8,
                    );
                }
            }
            p = (&raw mut regexp as *mut ::core::ffi::c_char)
                .offset(2 as ::core::ffi::c_int as isize);
            *regexp_list_it = it;
            regexp_list_it = &raw mut (*it).next;
        } else {
            backtrack = p;
            let fresh4 = p;
            p = p.offset(1);
            *fresh4 = '|' as i32 as ::core::ffi::c_char;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_blacklist_shutdown(mut blacklist: *mut zend_blacklist) {
    if php_zend_type_core::ptr_is_absent((*blacklist).entries.is_null()) {
        return;
    }
    let mut p: *mut zend_blacklist_entry = (*blacklist).entries;
    let mut end: *mut zend_blacklist_entry = (*blacklist).entries.offset((*blacklist).pos as isize);
    while p < end {
        free((*p).path as *mut ::core::ffi::c_void);
        p = p.offset(1);
    }
    free((*blacklist).entries as *mut ::core::ffi::c_void);
    (*blacklist).entries = ::core::ptr::null_mut::<zend_blacklist_entry>();
    if php_zend_type_core::ptr_is_present((*blacklist).regexp_list.is_null()) {
        let mut temp: *mut zend_regexp_list = ::core::ptr::null_mut::<zend_regexp_list>();
        let mut it: *mut zend_regexp_list = (*blacklist).regexp_list;
        while php_zend_type_core::ptr_is_present(it.is_null()) {
            php_pcre2_code_free((*it).re);
            temp = it;
            it = (*it).next;
            free(temp as *mut ::core::ffi::c_void);
        }
    }
}
#[inline]
unsafe extern "C" fn zend_accel_blacklist_allocate(mut blacklist: *mut zend_blacklist) {
    if (*blacklist).pos == (*blacklist).size {
        (*blacklist).size += ZEND_BLACKLIST_BLOCK_SIZE;
        (*blacklist).entries = realloc(
            (*blacklist).entries as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<zend_blacklist_entry>() as size_t)
                .wrapping_mul((*blacklist).size as size_t),
        ) as *mut zend_blacklist_entry;
    }
}
unsafe extern "C" fn zend_accel_blacklist_loadone(
    mut blacklist: *mut zend_blacklist,
    mut filename: *mut ::core::ffi::c_char,
) {
    let mut buf: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut real_path: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut blacklist_path: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut path_length: ::core::ffi::c_int = 0;
    let mut blacklist_path_length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    fp = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Cannot load blacklist file: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    }
    zend_accel_error(
        ACCEL_LOG_DEBUG,
        b"Loading blacklist file:  '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    if !tsrm_realpath(filename, &raw mut buf as *mut ::core::ffi::c_char).is_null() {
        blacklist_path_length = zend_dirname(
            &raw mut buf as *mut ::core::ffi::c_char,
            strlen(&raw mut buf as *mut ::core::ffi::c_char),
        ) as ::core::ffi::c_int;
        blacklist_path = zend_strndup(
            &raw mut buf as *mut ::core::ffi::c_char,
            blacklist_path_length as size_t,
        );
    }
    memset(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 4097]>() as size_t,
    );
    memset(
        &raw mut real_path as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 4097]>() as size_t,
    );
    while !fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXPATHLEN, fp).is_null() {
        let mut path_dup: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut pbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        path_length = strlen(&raw mut buf as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
        if path_length > 0 as ::core::ffi::c_int
            && buf[(path_length - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                == '\n' as i32
        {
            path_length -= 1;
            buf[path_length as usize] = 0 as ::core::ffi::c_char;
            if path_length > 0 as ::core::ffi::c_int
                && buf[(path_length - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    == '\r' as i32
            {
                path_length -= 1;
                buf[path_length as usize] = 0 as ::core::ffi::c_char;
            }
        }
        pbuf = (&raw mut buf as *mut ::core::ffi::c_char).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_char;
        while *pbuf as ::core::ffi::c_int == '\r' as i32 {
            let fresh5 = pbuf;
            pbuf = pbuf.offset(1);
            *fresh5 = 0 as ::core::ffi::c_char;
            path_length -= 1;
        }
        if path_length > 0 as ::core::ffi::c_int
            && *pbuf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '"' as i32
            && *pbuf.offset((path_length - 1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                == '"' as i32
        {
            let fresh6 = pbuf;
            pbuf = pbuf.offset(1);
            *fresh6 = 0 as ::core::ffi::c_char;
            path_length -= 2 as ::core::ffi::c_int;
        }
        if path_length <= 0 as ::core::ffi::c_int {
            continue;
        }
        if *pbuf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == ';' as i32 {
            continue;
        }
        path_dup = zend_strndup(pbuf, path_length as size_t);
        if php_zend_type_core::ptr_is_present(blacklist_path.is_null()) {
            expand_filepath_ex(
                path_dup,
                &raw mut real_path as *mut ::core::ffi::c_char,
                blacklist_path,
                blacklist_path_length as size_t,
            );
        } else {
            expand_filepath(path_dup, &raw mut real_path as *mut ::core::ffi::c_char);
        }
        path_length = strlen(&raw mut real_path as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
        free(path_dup as *mut ::core::ffi::c_void);
        zend_accel_blacklist_allocate(blacklist);
        (*(*blacklist).entries.offset((*blacklist).pos as isize)).path_length = path_length;
        let ref mut fresh7 = (*(*blacklist).entries.offset((*blacklist).pos as isize)).path;
        *fresh7 =
            malloc((path_length + 1 as ::core::ffi::c_int) as size_t) as *mut ::core::ffi::c_char;
        if (*(*blacklist).entries.offset((*blacklist).pos as isize))
            .path
            .is_null()
        {
            zend_accel_error_noreturn(
                ACCEL_LOG_ERROR,
                b"malloc() failed\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*(*blacklist).entries.offset((*blacklist).pos as isize)).id = (*blacklist).pos;
        memcpy(
            (*(*blacklist).entries.offset((*blacklist).pos as isize)).path
                as *mut ::core::ffi::c_void,
            &raw mut real_path as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (path_length + 1 as ::core::ffi::c_int) as size_t,
        );
        (*blacklist).pos += 1;
    }
    fclose(fp);
    if php_zend_type_core::ptr_is_present(blacklist_path.is_null()) {
        free(blacklist_path as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_blacklist_load(
    mut blacklist: *mut zend_blacklist,
    mut filename: *mut ::core::ffi::c_char,
) {
    let mut globbuf: php_glob_t = php_glob_t {
        gl_pathc: 0,
        gl_matchc: 0,
        gl_offs: 0,
        gl_flags: 0,
        gl_pathv: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        gl_statv: ::core::ptr::null_mut::<*mut zend_stat_t>(),
        gl_errfunc: None,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut ret: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint = 0;
    memset(
        &raw mut globbuf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_glob_t>() as size_t,
    );
    ret = php_glob(filename, 0 as ::core::ffi::c_int, None, &raw mut globbuf);
    if ret == PHP_GLOB_NOMATCH || php_zend_type_core::value_is_zero(globbuf.gl_pathc) {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"No blacklist file found matching: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < globbuf.gl_pathc {
            zend_accel_blacklist_loadone(blacklist, *globbuf.gl_pathv.offset(i as isize));
            i = i.wrapping_add(1);
        }
        php_globfree(&raw mut globbuf);
    }
    zend_accel_blacklist_update_regexp(blacklist);
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_blacklist_is_blacklisted(
    mut blacklist: *mut zend_blacklist,
    mut verify_path: *mut ::core::ffi::c_char,
    mut verify_path_len: size_t,
) -> bool {
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut regexp_list_it: *mut zend_regexp_list = (*blacklist).regexp_list;
    let mut mctx: *mut pcre2_match_context_8 = php_pcre_mctx();
    if php_zend_type_core::ptr_is_absent(regexp_list_it.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    while php_zend_type_core::ptr_is_present(regexp_list_it.is_null()) {
        let mut match_data: *mut pcre2_match_data_8 =
            php_pcre_create_match_data(0 as uint32_t, (*regexp_list_it).re);
        if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
            continue;
        }
        let mut rc: ::core::ffi::c_int = php_pcre2_match(
            (*regexp_list_it).re,
            verify_path as PCRE2_SPTR8,
            verify_path_len,
            0 as size_t,
            0 as uint32_t,
            match_data,
            mctx,
        );
        if rc >= 0 as ::core::ffi::c_int {
            ret = 1 as ::core::ffi::c_int;
            php_pcre_free_match_data(match_data);
            break;
        } else {
            php_pcre_free_match_data(match_data);
            regexp_list_it = (*regexp_list_it).next;
        }
    }
    return php_zend_type_core::value_is_nonzero(ret);
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_blacklist_apply(
    mut blacklist: *mut zend_blacklist,
    mut func: blacklist_apply_func_arg_t,
    mut argument: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*blacklist).pos {
        func.expect("non-null function pointer")(
            (*blacklist).entries.offset(i as isize) as *mut zend_blacklist_entry,
            argument as *mut zval,
        );
        i += 1;
    }
}
pub const PCRE2_NO_AUTO_CAPTURE: ::core::ffi::c_uint = 0x2000 as ::core::ffi::c_uint;
pub const PCRE2_JIT_COMPLETE: ::core::ffi::c_uint = 0x1 as ::core::ffi::c_uint;
pub const PHP_GLOB_NOMATCH: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;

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
pub struct pcre2_real_code_8 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct pcre2_real_general_context_8 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct pcre2_real_compile_context_8 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct pcre2_real_match_data_8 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct pcre2_real_match_context_8 {
    _private: [u8; 0],
}
