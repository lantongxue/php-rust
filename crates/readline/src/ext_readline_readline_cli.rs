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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn pclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn dlsym(
        __handle: *mut ::core::ffi::c_void,
        __name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_execute_scripts(
        type_0: ::core::ffi::c_int,
        retval: *mut zval,
        file_count: ::core::ffi::c_int,
        ...
    ) -> zend_result;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_alter_ini_entry_chars_ex(
        name: *mut zend_string,
        value: *const ::core::ffi::c_char,
        value_length: size_t,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
        force_change: ::core::ffi::c_int,
    ) -> zend_result;
    fn display_ini_entries(module: *mut zend_module_entry);
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_move_forward_ex(
        ht: *const HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
    fn zend_hash_get_current_key_ex(
        ht: *const HashTable,
        str_index: *mut *mut zend_string,
        num_index: *mut zend_ulong,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_stream_init_filename(
        handle: *mut zend_file_handle,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_str_tolower_dup(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_eval_stringl(
        str: *const ::core::ffi::c_char,
        str_len: size_t,
        retval_ptr: *mut zval,
        string_name: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn php_write(buf: *mut ::core::ffi::c_void, size: size_t) -> size_t;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn readline(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn rl_completion_matches(
        _: *const ::core::ffi::c_char,
        _: Option<rl_compentry_func_t>,
    ) -> *mut *mut ::core::ffi::c_char;
    static mut rl_library_version: *const ::core::ffi::c_char;
    static mut rl_attempted_completion_function: Option<rl_completion_func_t>;
    static mut rl_special_prefixes: *const ::core::ffi::c_char;
    static mut rl_completion_append_character: ::core::ffi::c_int;
    fn add_history(_: *const ::core::ffi::c_char);
    fn read_history(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn append_history(
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_readline_completion_cb(
        text: *const ::core::ffi::c_char,
        start: ::core::ffi::c_int,
        end: ::core::ffi::c_int,
    ) -> *mut *mut ::core::ffi::c_char;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
pub type zend_stream_fsizer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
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
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type rl_compentry_func_t = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char;
pub type rl_completion_func_t = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
) -> *mut *mut ::core::ffi::c_char;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cli_shell_callbacks_t {
    pub cli_shell_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub cli_shell_ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub cli_shell_run: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cli_readline_globals {
    pub pager: *mut ::core::ffi::c_char,
    pub prompt: *mut ::core::ffi::c_char,
    pub prompt_str: *mut smart_str,
}
pub type zend_cli_readline_globals = _zend_cli_readline_globals;
pub const outside: php_code_type = 9;
pub const heredoc: php_code_type = 8;
pub const comment_block: php_code_type = 6;
pub const dstring_esc: php_code_type = 4;
pub const dstring: php_code_type = 2;
pub const sstring_esc: php_code_type = 3;
pub const sstring: php_code_type = 1;
pub type php_code_type = ::core::ffi::c_uint;
pub const heredoc_start: php_code_type = 7;
pub const comment_line: php_code_type = 5;
pub const body: php_code_type = 0;
pub const RTLD_DEFAULT: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_INI_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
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
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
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
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> zend_result {
    return (if zend_hash_get_current_key_type_ex(ht, pos) as ::core::ffi::c_uint
        == HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements(
    mut ht: *const HashTable,
) -> zend_result {
    return zend_hash_has_more_elements_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_key(
    mut ht: *const HashTable,
    mut str_index: *mut *mut zend_string,
    mut num_index: *mut zend_ulong,
) -> zend_hash_key_type {
    return zend_hash_get_current_key_ex(
        ht,
        str_index,
        num_index,
        &raw const (*ht).nInternalPointer,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 11134633272703239884;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 11134633272703239884;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        11134633272703239884 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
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
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc(
            (*str).s as *mut zend_string,
            (*(*str).s).len,
            persistent,
        ) as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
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
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const PHP_INI_USER: ::core::ffi::c_int = ZEND_INI_USER;
pub const PHP_INI_STAGE_RUNTIME: ::core::ffi::c_int = ZEND_INI_STAGE_RUNTIME;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const DEFAULT_PROMPT: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"\\b \\> \0")
};
#[no_mangle]
pub static mut cli_readline_globals: zend_cli_readline_globals = _zend_cli_readline_globals {
    pager: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    prompt: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    prompt_str: ::core::ptr::null::<smart_str>() as *mut smart_str,
};
static mut php_last_char: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
static mut pager_pipe: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
unsafe extern "C" fn readline_shell_write(
    mut str: *const ::core::ffi::c_char,
    mut str_length: size_t,
) -> size_t {
    if php_zend_type_core::ptr_is_present(cli_readline_globals.prompt_str.is_null()) {
        smart_str_appendl(cli_readline_globals.prompt_str, str, str_length);
        return str_length;
    }
    if php_zend_type_core::ptr_is_present(cli_readline_globals.pager.is_null())
        && php_zend_type_core::value_is_nonzero(*cli_readline_globals.pager as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(pager_pipe.is_null())
    {
        pager_pipe = popen(
            cli_readline_globals.pager,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(pager_pipe.is_null()) {
        return fwrite(
            str as *const ::core::ffi::c_void,
            1 as size_t,
            if str_length < 16384 as size_t { str_length } else { 16384 as size_t },
            pager_pipe,
        ) as size_t;
    }
    return -(1 as ::core::ffi::c_int) as size_t;
}
unsafe extern "C" fn readline_shell_ub_write(
    mut str: *const ::core::ffi::c_char,
    mut str_length: size_t,
) -> size_t {
    php_last_char = *str.offset(str_length.wrapping_sub(1 as size_t) as isize);
    return -(1 as ::core::ffi::c_int) as size_t;
}
pub unsafe extern "C" fn cli_readline_init_globals(mut rg: *mut zend_cli_readline_globals) {
    (*rg).pager = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*rg).prompt = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*rg).prompt_str = ::core::ptr::null_mut::<smart_str>();
}
pub static mut ini_entries: [zend_ini_entry_def; 3] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 3];
unsafe extern "C" fn cli_get_prompt(
    mut block: *mut ::core::ffi::c_char,
    mut prompt: ::core::ffi::c_char,
) -> *mut zend_string {
    let mut retval: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut prompt_spec: *mut ::core::ffi::c_char = (if !cli_readline_globals
        .prompt
        .is_null()
    {
        cli_readline_globals.prompt as *const ::core::ffi::c_char
    } else {
        DEFAULT_PROMPT.as_ptr()
    }) as *mut ::core::ffi::c_char;
    let mut unicode_warned: bool = false_0 != 0;
    while *prompt_spec != 0 {
        if *prompt_spec as ::core::ffi::c_int == '\\' as i32 {
            match *prompt_spec.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
            {
                92 => {
                    smart_str_appendc(
                        &raw mut retval,
                        '\\' as i32 as ::core::ffi::c_char,
                    );
                    prompt_spec = prompt_spec.offset(1);
                }
                110 => {
                    smart_str_appendc(
                        &raw mut retval,
                        '\n' as i32 as ::core::ffi::c_char,
                    );
                    prompt_spec = prompt_spec.offset(1);
                }
                116 => {
                    smart_str_appendc(
                        &raw mut retval,
                        '\t' as i32 as ::core::ffi::c_char,
                    );
                    prompt_spec = prompt_spec.offset(1);
                }
                101 => {
                    smart_str_appendc(
                        &raw mut retval,
                        '\u{1b}' as i32 as ::core::ffi::c_char,
                    );
                    prompt_spec = prompt_spec.offset(1);
                }
                118 => {
                    smart_str_appends(&raw mut retval, PHP_VERSION.as_ptr());
                    prompt_spec = prompt_spec.offset(1);
                }
                98 => {
                    smart_str_appends(&raw mut retval, block);
                    prompt_spec = prompt_spec.offset(1);
                }
                62 => {
                    smart_str_appendc(&raw mut retval, prompt);
                    prompt_spec = prompt_spec.offset(1);
                }
                96 => {
                    smart_str_appendc(
                        &raw mut retval,
                        '`' as i32 as ::core::ffi::c_char,
                    );
                    prompt_spec = prompt_spec.offset(1);
                }
                _ => {
                    smart_str_appendc(
                        &raw mut retval,
                        '\\' as i32 as ::core::ffi::c_char,
                    );
                }
            }
        } else if *prompt_spec as ::core::ffi::c_int == '`' as i32 {
            let mut prompt_end: *mut ::core::ffi::c_char = strstr(
                prompt_spec.offset(1 as ::core::ffi::c_int as isize),
                b"`\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut code: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if php_zend_type_core::ptr_is_present(prompt_end.is_null()) {
                code = _estrndup(
                    prompt_spec.offset(1 as ::core::ffi::c_int as isize),
                    (prompt_end.offset_from(prompt_spec) as ::core::ffi::c_long
                        - 1 as ::core::ffi::c_long) as size_t,
                );
                cli_readline_globals.prompt_str = &raw mut retval;
                let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
                let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                    __jmpbuf: [0; 8],
                    __mask_was_saved: 0,
                    __saved_mask: __sigset_t { __val: [0; 16] },
                }; 1];
                executor_globals.bailout = &raw mut __bailout;
                if __sigsetjmp(
                    &raw mut __bailout as *mut __jmp_buf_tag,
                    0 as ::core::ffi::c_int,
                ) == 0 as ::core::ffi::c_int
                {
                    zend_eval_stringl(
                        code,
                        (prompt_end.offset_from(prompt_spec) as ::core::ffi::c_long
                            - 1 as ::core::ffi::c_long) as size_t,
                        ::core::ptr::null_mut::<zval>(),
                        b"php prompt code\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                executor_globals.bailout = __orig_bailout;
                cli_readline_globals.prompt_str = ::core::ptr::null_mut::<smart_str>();
                _efree(code as *mut ::core::ffi::c_void);
                prompt_spec = prompt_end;
            }
        } else if *prompt_spec as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int == 0 {
            smart_str_appendc(&raw mut retval, *prompt_spec);
        } else {
            if !unicode_warned {
                zend_error(
                    E_WARNING,
                    b"prompt contains unsupported unicode characters\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                unicode_warned = true_0 != 0;
            }
            smart_str_appendc(&raw mut retval, '?' as i32 as ::core::ffi::c_char);
        }
        prompt_spec = prompt_spec.offset(1);
    }
    return smart_str_extract(&raw mut retval);
}
unsafe extern "C" fn cli_is_valid_code(
    mut code: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut prompt: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut valid_end: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut last_valid_end: ::core::ffi::c_int = 0;
    let mut brackets_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut brace_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: size_t = 0;
    let mut code_type: php_code_type = body;
    let mut heredoc_tag: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut heredoc_len: size_t = 0;
    i = 0 as size_t;
    while i < len {
        match code_type as ::core::ffi::c_uint {
            1 => {
                if *code.offset(i as isize) as ::core::ffi::c_int == '\\' as i32 {
                    code_type = sstring_esc;
                } else if *code.offset(i as isize) as ::core::ffi::c_int == '\'' as i32 {
                    code_type = body;
                }
            }
            3 => {
                code_type = sstring;
            }
            2 => {
                if *code.offset(i as isize) as ::core::ffi::c_int == '\\' as i32 {
                    code_type = dstring_esc;
                } else if *code.offset(i as isize) as ::core::ffi::c_int == '"' as i32 {
                    code_type = body;
                }
            }
            4 => {
                code_type = dstring;
            }
            5 => {
                if *code.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
                    code_type = body;
                }
            }
            6 => {
                if *code.offset(i.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int == '*' as i32
                    && *code.offset(i as isize) as ::core::ffi::c_int == '/' as i32
                {
                    code_type = body;
                    valid_end = last_valid_end;
                }
            }
            7 => {
                match *code.offset(i as isize) as ::core::ffi::c_int {
                    32 | 9 | 39 | 34 => {}
                    13 | 10 => {
                        if php_zend_type_core::ptr_is_present(heredoc_tag.is_null()) {
                            code_type = heredoc;
                        } else {
                            code_type = body;
                        }
                    }
                    _ => {
                        if php_zend_type_core::ptr_is_absent(heredoc_tag.is_null()) {
                            heredoc_tag = code.offset(i as isize);
                        }
                        heredoc_len = heredoc_len.wrapping_add(1);
                    }
                }
            }
            8 => {
                if strncmp(
                    code
                        .offset(i as isize)
                        .offset(-(heredoc_len as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                    heredoc_tag,
                    heredoc_len,
                ) == 0
                {
                    let mut c: ::core::ffi::c_uchar = *code
                        .offset(i.wrapping_add(1 as size_t) as isize)
                        as ::core::ffi::c_uchar;
                    let mut p: *mut ::core::ffi::c_char = code
                        .offset(i as isize)
                        .offset(-(heredoc_len as isize));
                    if !(c as ::core::ffi::c_int >= 'A' as i32
                        && c as ::core::ffi::c_int <= 'Z' as i32
                        || c as ::core::ffi::c_int >= 'a' as i32
                            && c as ::core::ffi::c_int <= 'z' as i32
                        || c as ::core::ffi::c_int >= '0' as i32
                            && c as ::core::ffi::c_int <= '9' as i32
                        || c as ::core::ffi::c_int == '_' as i32
                        || c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int)
                    {
                        while *p as ::core::ffi::c_int == ' ' as i32
                            || *p as ::core::ffi::c_int == '\t' as i32
                        {
                            p = p.offset(-1);
                        }
                        if !(*p as ::core::ffi::c_int != '\n' as i32) {
                            code_type = body;
                        }
                    }
                }
            }
            9 => {
                if php_zend_type_core::value_is_nonzero(compiler_globals.short_tags as ::core::ffi::c_int)
                    && strncmp(
                        code
                            .offset(i as isize)
                            .offset(-(1 as ::core::ffi::c_int as isize)),
                        b"<?\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    ) == 0
                    || i > 3 as size_t
                        && strncmp(
                            code
                                .offset(i as isize)
                                .offset(-(4 as ::core::ffi::c_int as isize)),
                            b"<?php\0" as *const u8 as *const ::core::ffi::c_char,
                            5 as size_t,
                        ) == 0
                {
                    code_type = body;
                }
            }
            _ => {
                match *code.offset(i as isize) as ::core::ffi::c_int {
                    123 => {
                        brackets_count += 1;
                        valid_end = 0 as ::core::ffi::c_int;
                    }
                    125 => {
                        if brackets_count > 0 as ::core::ffi::c_int {
                            brackets_count -= 1;
                        }
                        valid_end = if php_zend_type_core::value_is_nonzero(brackets_count) {
                            0 as ::core::ffi::c_int
                        } else {
                            1 as ::core::ffi::c_int
                        };
                    }
                    40 => {
                        brace_count += 1;
                        valid_end = 0 as ::core::ffi::c_int;
                    }
                    41 => {
                        if brace_count > 0 as ::core::ffi::c_int {
                            brace_count -= 1;
                        }
                        valid_end = 0 as ::core::ffi::c_int;
                    }
                    59 => {
                        valid_end = (brace_count == 0 as ::core::ffi::c_int
                            && brackets_count == 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                    }
                    32 | 13 | 10 | 9 => {}
                    39 => {
                        code_type = sstring;
                    }
                    34 => {
                        code_type = dstring;
                    }
                    35 => {
                        if *code.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int == '[' as i32
                        {
                            valid_end = 0 as ::core::ffi::c_int;
                        } else {
                            code_type = comment_line;
                        }
                    }
                    47 => {
                        if *code.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int == '/' as i32
                        {
                            i = i.wrapping_add(1);
                            code_type = comment_line;
                        } else if *code.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int == '*' as i32
                        {
                            last_valid_end = valid_end;
                            valid_end = 0 as ::core::ffi::c_int;
                            code_type = comment_block;
                            i = i.wrapping_add(1);
                        } else {
                            valid_end = 0 as ::core::ffi::c_int;
                        }
                    }
                    63 => {
                        if *code.offset(i.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int == '>' as i32
                        {
                            i = i.wrapping_add(1);
                            code_type = outside;
                        } else {
                            valid_end = 0 as ::core::ffi::c_int;
                        }
                    }
                    60 => {
                        valid_end = 0 as ::core::ffi::c_int;
                        if i.wrapping_add(2 as size_t) < len
                            && *code.offset(i.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int == '<' as i32
                            && *code.offset(i.wrapping_add(2 as size_t) as isize)
                                as ::core::ffi::c_int == '<' as i32
                        {
                            i = i.wrapping_add(2 as size_t);
                            code_type = heredoc_start;
                            heredoc_tag = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            heredoc_len = 0 as size_t;
                        }
                    }
                    _ => {
                        valid_end = 0 as ::core::ffi::c_int;
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    match code_type as ::core::ffi::c_uint {
        1 | 3 => {
            *prompt = cli_get_prompt(
                b"php\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                '\'' as i32 as ::core::ffi::c_char,
            );
        }
        2 | 4 => {
            *prompt = cli_get_prompt(
                b"php\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                '"' as i32 as ::core::ffi::c_char,
            );
        }
        6 => {
            *prompt = cli_get_prompt(
                b"/* \0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                '>' as i32 as ::core::ffi::c_char,
            );
        }
        8 => {
            *prompt = cli_get_prompt(
                b"<<<\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                '>' as i32 as ::core::ffi::c_char,
            );
        }
        9 => {
            *prompt = cli_get_prompt(
                b"   \0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                '>' as i32 as ::core::ffi::c_char,
            );
        }
        _ => {
            if php_zend_type_core::value_is_nonzero(brace_count) {
                *prompt = cli_get_prompt(
                    b"php\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    '(' as i32 as ::core::ffi::c_char,
                );
            } else if php_zend_type_core::value_is_nonzero(brackets_count) {
                *prompt = cli_get_prompt(
                    b"php\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    '{' as i32 as ::core::ffi::c_char,
                );
            } else {
                *prompt = cli_get_prompt(
                    b"php\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    '>' as i32 as ::core::ffi::c_char,
                );
            }
        }
    }
    if php_zend_type_core::value_is_zero(valid_end) || php_zend_type_core::value_is_nonzero(brackets_count) {
        return 0 as ::core::ffi::c_int
    } else {
        return 1 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn cli_completion_generator_ht(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
    mut ht: *mut HashTable,
    mut pData: *mut *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_char {
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut number: zend_ulong = 0;
    if *state % 2 as ::core::ffi::c_int == 0 {
        zend_hash_internal_pointer_reset(ht);
        *state += 1;
    }
    while zend_hash_has_more_elements(ht) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        zend_hash_get_current_key(ht, &raw mut name, &raw mut number);
        if php_zend_type_core::value_is_zero(textlen)
            || strncmp(&raw mut (*name).val as *mut ::core::ffi::c_char, text, textlen)
                == 0
        {
            if php_zend_type_core::ptr_is_present(pData.is_null()) {
                *pData = zend_hash_get_current_data_ptr_ex(
                    ht,
                    &raw mut (*ht).nInternalPointer,
                );
            }
            zend_hash_move_forward(ht);
            return &raw mut (*name).val as *mut ::core::ffi::c_char;
        }
        if zend_hash_move_forward(ht) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            break;
        }
    }
    *state += 1;
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn cli_completion_generator_var(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut symbol_table: *mut zend_array = &raw mut executor_globals.symbol_table;
    retval = cli_completion_generator_ht(
        text.offset(1 as ::core::ffi::c_int as isize),
        textlen.wrapping_sub(1 as size_t),
        state,
        symbol_table as *mut HashTable,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    tmp = retval;
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
        retval = malloc(strlen(tmp).wrapping_add(2 as size_t))
            as *mut ::core::ffi::c_char;
        *retval.offset(0 as ::core::ffi::c_int as isize) = '$' as i32
            as ::core::ffi::c_char;
        strcpy(
            retval.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            tmp,
        );
        rl_completion_append_character = '\0' as i32;
    }
    return retval;
}
unsafe extern "C" fn cli_completion_generator_ini(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    retval = cli_completion_generator_ht(
        text.offset(1 as ::core::ffi::c_int as isize),
        textlen.wrapping_sub(1 as size_t),
        state,
        executor_globals.ini_directives,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    tmp = retval;
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
        retval = malloc(strlen(tmp).wrapping_add(2 as size_t))
            as *mut ::core::ffi::c_char;
        *retval.offset(0 as ::core::ffi::c_int as isize) = '#' as i32
            as ::core::ffi::c_char;
        strcpy(
            retval.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            tmp,
        );
        rl_completion_append_character = '=' as i32;
    }
    return retval;
}
unsafe extern "C" fn cli_completion_generator_func(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
    mut ht: *mut HashTable,
) -> *mut ::core::ffi::c_char {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut retval: *mut ::core::ffi::c_char = cli_completion_generator_ht(
        text,
        textlen,
        state,
        ht,
        &raw mut func as *mut *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
        rl_completion_append_character = '(' as i32;
        retval = strdup(
            &raw mut (*(*func).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
    return retval;
}
unsafe extern "C" fn cli_completion_generator_class(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut retval: *mut ::core::ffi::c_char = cli_completion_generator_ht(
        text,
        textlen,
        state,
        executor_globals.class_table,
        &raw mut ce as *mut *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
        rl_completion_append_character = '\0' as i32;
        retval = strdup(&raw mut (*(*ce).name).val as *mut ::core::ffi::c_char);
    }
    return retval;
}
unsafe extern "C" fn cli_completion_generator_define(
    mut text: *const ::core::ffi::c_char,
    mut textlen: size_t,
    mut state: *mut ::core::ffi::c_int,
    mut ht: *mut HashTable,
) -> *mut ::core::ffi::c_char {
    let mut pce: *mut *mut zend_class_entry = ::core::ptr::null_mut::<
        *mut zend_class_entry,
    >();
    let mut retval: *mut ::core::ffi::c_char = cli_completion_generator_ht(
        text,
        textlen,
        state,
        ht,
        &raw mut pce as *mut *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
        rl_completion_append_character = '\0' as i32;
        retval = strdup(retval);
    }
    return retval;
}
static mut cli_completion_state: ::core::ffi::c_int = 0;
unsafe extern "C" fn cli_completion_generator(
    mut text: *const ::core::ffi::c_char,
    mut index: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut textlen: size_t = strlen(text);
    if php_zend_type_core::value_is_zero(index) {
        cli_completion_state = 0 as ::core::ffi::c_int;
    }
    if *text.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '$' as i32
    {
        retval = cli_completion_generator_var(
            text,
            textlen,
            &raw mut cli_completion_state,
        );
    } else if *text.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '#' as i32
        && *text.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '[' as i32
    {
        retval = cli_completion_generator_ini(
            text,
            textlen,
            &raw mut cli_completion_state,
        );
    } else {
        let mut lc_text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut class_name_end: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut constant_text: *const ::core::ffi::c_char = text;
        let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        class_name_end = strstr(
            text,
            b"::\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(class_name_end.is_null()) {
            let mut class_name_len: size_t = class_name_end.offset_from(text)
                as ::core::ffi::c_long as size_t;
            class_name = zend_string_alloc(class_name_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
            zend_str_tolower_copy(
                &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                text,
                class_name_len,
            );
            ce = zend_lookup_class(class_name);
            if php_zend_type_core::ptr_is_absent(ce.is_null()) {
                zend_string_release_ex(
                    class_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            constant_text = class_name_end.offset(2 as ::core::ffi::c_int as isize);
            lc_text = zend_str_tolower_dup(
                class_name_end.offset(2 as ::core::ffi::c_int as isize),
                textlen.wrapping_sub(2 as size_t).wrapping_sub(class_name_len),
            );
            textlen = textlen.wrapping_sub(class_name_len.wrapping_add(2 as size_t));
        } else {
            lc_text = zend_str_tolower_dup(text, textlen);
        }
        let mut current_block_25: u64;
        match cli_completion_state {
            0 | 1 => {
                retval = cli_completion_generator_func(
                    lc_text,
                    textlen,
                    &raw mut cli_completion_state,
                    if php_zend_type_core::ptr_is_present(ce.is_null()) {
                        &raw mut (*ce).function_table
                    } else {
                        executor_globals.function_table
                    },
                );
                if php_zend_type_core::ptr_is_present(retval.is_null()) {
                    current_block_25 = 4775909272756257391;
                } else {
                    current_block_25 = 2461095286239477357;
                }
            }
            2 | 3 => {
                current_block_25 = 2461095286239477357;
            }
            4 | 5 => {
                current_block_25 = 18335943808084595365;
            }
            _ => {
                current_block_25 = 4775909272756257391;
            }
        }
        match current_block_25 {
            2461095286239477357 => {
                retval = cli_completion_generator_define(
                    constant_text,
                    textlen,
                    &raw mut cli_completion_state,
                    if php_zend_type_core::ptr_is_present(ce.is_null()) {
                        &raw mut (*ce).constants_table
                    } else {
                        executor_globals.zend_constants
                    },
                );
                if php_zend_type_core::ptr_is_present(retval.is_null()) || php_zend_type_core::ptr_is_present(ce.is_null()) {
                    current_block_25 = 4775909272756257391;
                } else {
                    current_block_25 = 18335943808084595365;
                }
            }
            _ => {}
        }
        match current_block_25 {
            18335943808084595365 => {
                retval = cli_completion_generator_class(
                    lc_text,
                    textlen,
                    &raw mut cli_completion_state,
                );
            }
            _ => {}
        }
        _efree(lc_text as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(class_name.is_null()) {
            zend_string_release_ex(
                class_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if php_zend_type_core::ptr_is_present(ce.is_null()) && php_zend_type_core::ptr_is_present(retval.is_null()) {
            let mut len: size_t = (*(*ce).name)
                .len
                .wrapping_add(2 as size_t)
                .wrapping_add(strlen(retval))
                .wrapping_add(1 as size_t);
            let mut tmp: *mut ::core::ffi::c_char = malloc(len)
                as *mut ::core::ffi::c_char;
            ap_php_snprintf(
                tmp,
                len,
                b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                retval,
            );
            free(retval as *mut ::core::ffi::c_void);
            retval = tmp;
        }
    }
    return retval;
}
unsafe extern "C" fn cli_code_completion(
    mut text: *const ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> *mut *mut ::core::ffi::c_char {
    return rl_completion_matches(
        text,
        Some(
            cli_completion_generator
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> *mut ::core::ffi::c_char,
        ),
    );
}
unsafe extern "C" fn readline_shell_run() -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut size: size_t = 4096 as size_t;
    let mut pos: size_t = 0 as size_t;
    let mut len: size_t = 0;
    let mut code: *mut ::core::ffi::c_char = (if 0 != 0 {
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
    }) as *mut ::core::ffi::c_char;
    let mut prompt: *mut zend_string = cli_get_prompt(
        b"php\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        '>' as i32 as ::core::ffi::c_char,
    );
    let mut history_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut history_lines_to_write: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(core_globals.auto_prepend_file.is_null())
        && *core_globals.auto_prepend_file.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int != 0
    {
        let mut prepend_file: zend_file_handle = _zend_file_handle {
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
        zend_stream_init_filename(&raw mut prepend_file, core_globals.auto_prepend_file);
        zend_execute_scripts(
            ZEND_REQUIRE,
            ::core::ptr::null_mut::<zval>(),
            1 as ::core::ffi::c_int,
            &raw mut prepend_file,
        );
        zend_destroy_file_handle(&raw mut prepend_file);
    }
    let mut histfile_env_name: *const ::core::ffi::c_char = b"PHP_HISTFILE\0"
        as *const u8 as *const ::core::ffi::c_char;
    if !getenv(histfile_env_name).is_null() {
        zend_spprintf(
            &raw mut history_file,
            MAXPATHLEN as size_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            getenv(histfile_env_name),
        );
    } else {
        zend_spprintf(
            &raw mut history_file,
            MAXPATHLEN as size_t,
            b"%s/.php_history\0" as *const u8 as *const ::core::ffi::c_char,
            getenv(b"HOME\0" as *const u8 as *const ::core::ffi::c_char),
        );
    }
    if rl_attempted_completion_function
        != Some(
            php_readline_completion_cb
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> *mut *mut ::core::ffi::c_char,
        )
    {
        rl_attempted_completion_function = Some(
            cli_code_completion
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> *mut *mut ::core::ffi::c_char,
        ) as Option<rl_completion_func_t>;
    }
    rl_special_prefixes = b"$\0" as *const u8 as *const ::core::ffi::c_char;
    read_history(history_file);
    executor_globals.exit_status = 0 as ::core::ffi::c_int;
    loop {
        line = readline(&raw mut (*prompt).val as *mut ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(line.is_null()) {
            break;
        }
        if strcmp(line, b"exit\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
            || strcmp(line, b"quit\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
        {
            free(line as *mut ::core::ffi::c_void);
            break;
        } else if php_zend_type_core::value_is_zero(pos) && *line == 0 {
            free(line as *mut ::core::ffi::c_void);
        } else {
            len = strlen(line);
            if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '#' as i32
                && *line.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '[' as i32
            {
                let mut param: *mut ::core::ffi::c_char = strstr(
                    line.offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                    b"=\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present(param.is_null()) {
                    let mut cmd: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    param = param.offset(1);
                    cmd = zend_string_init(
                        line.offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char,
                        (param
                            .offset_from(
                                line.offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                            ) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
                            as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    zend_alter_ini_entry_chars_ex(
                        cmd,
                        param,
                        strlen(param),
                        PHP_INI_USER,
                        PHP_INI_STAGE_RUNTIME,
                        0 as ::core::ffi::c_int,
                    );
                    zend_string_release_ex(
                        cmd as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    add_history(line);
                    zend_string_release_ex(
                        prompt as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    prompt = cli_get_prompt(
                        b"php\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        '>' as i32 as ::core::ffi::c_char,
                    );
                    free(line as *mut ::core::ffi::c_void);
                    continue;
                }
            }
            if pos.wrapping_add(len).wrapping_add(2 as size_t) > size {
                size = pos.wrapping_add(len).wrapping_add(2 as size_t);
                code = _erealloc(code as *mut ::core::ffi::c_void, size)
                    as *mut ::core::ffi::c_char;
            }
            memcpy(
                code.offset(pos as isize) as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                line as *const ::core::ffi::c_void,
                len,
            );
            pos = pos.wrapping_add(len);
            *code.offset(pos as isize) = '\n' as i32 as ::core::ffi::c_char;
            pos = pos.wrapping_add(1);
            *code.offset(pos as isize) = '\0' as i32 as ::core::ffi::c_char;
            if *line != 0 {
                add_history(line);
                history_lines_to_write += 1 as ::core::ffi::c_int;
            }
            free(line as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                prompt as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if cli_is_valid_code(code, pos, &raw mut prompt) == 0 {
                continue;
            }
            if php_zend_type_core::value_is_nonzero(history_lines_to_write) {
                append_history(history_lines_to_write, history_file);
                history_lines_to_write = 0 as ::core::ffi::c_int;
            }
            let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
            let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                __jmpbuf: [0; 8],
                __mask_was_saved: 0,
                __saved_mask: __sigset_t { __val: [0; 16] },
            }; 1];
            executor_globals.bailout = &raw mut __bailout;
            if __sigsetjmp(
                &raw mut __bailout as *mut __jmp_buf_tag,
                0 as ::core::ffi::c_int,
            ) == 0 as ::core::ffi::c_int
            {
                zend_eval_stringl(
                    code,
                    pos,
                    ::core::ptr::null_mut::<zval>(),
                    b"php shell code\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            executor_globals.bailout = __orig_bailout;
            pos = 0 as size_t;
            if php_zend_type_core::ptr_is_absent(pager_pipe.is_null()) && php_last_char as ::core::ffi::c_int != '\0' as i32
                && php_last_char as ::core::ffi::c_int != '\n' as i32
            {
                php_write(
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    1 as size_t,
                );
            }
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                zend_exception_error(executor_globals.exception, E_WARNING);
            }
            if php_zend_type_core::ptr_is_present(pager_pipe.is_null()) {
                pclose(pager_pipe);
                pager_pipe = ::core::ptr::null_mut::<FILE>();
            }
            php_last_char = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    _efree(history_file as *mut ::core::ffi::c_void);
    _efree(code as *mut ::core::ffi::c_void);
    zend_string_release_ex(prompt as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return executor_globals.exit_status;
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_cli_readline(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        cli_readline_init_globals(&raw mut cli_readline_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    let mut cb: *mut cli_shell_callbacks_t = ::core::ptr::null_mut::<
        cli_shell_callbacks_t,
    >();
    // Round 542: globals init + REGISTER_INI_ENTRIES stripped
    // from the per-request MINIT (harness Once, round-20 pattern);
    // the dlsym shell callback installation below stays.
    cb = ::core::ptr::null_mut::<cli_shell_callbacks_t>();
    let mut get_callbacks: Option<
        unsafe extern "C" fn() -> *mut cli_shell_callbacks_t,
    > = None;
    get_callbacks = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<unsafe extern "C" fn() -> *mut cli_shell_callbacks_t>,
    >(
        dlsym(
            RTLD_DEFAULT,
            b"php_cli_get_shell_callbacks\0" as *const u8 as *const ::core::ffi::c_char,
        ),
    );
    if get_callbacks.is_some() {
        cb = get_callbacks.expect("non-null function pointer")();
    }
    if php_zend_type_core::ptr_is_present(cb.is_null()) {
        (*cb).cli_shell_write = Some(
            readline_shell_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ) as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
        (*cb).cli_shell_ub_write = Some(
            readline_shell_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ) as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
        (*cb).cli_shell_run = Some(
            readline_shell_run as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ) as Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_cli_readline(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut cb: *mut cli_shell_callbacks_t = ::core::ptr::null_mut::<
        cli_shell_callbacks_t,
    >();
    zend_unregister_ini_entries_ex(module_number, type_0);
    cb = ::core::ptr::null_mut::<cli_shell_callbacks_t>();
    let mut get_callbacks: Option<
        unsafe extern "C" fn() -> *mut cli_shell_callbacks_t,
    > = None;
    get_callbacks = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<unsafe extern "C" fn() -> *mut cli_shell_callbacks_t>,
    >(
        dlsym(
            RTLD_DEFAULT,
            b"php_cli_get_shell_callbacks\0" as *const u8 as *const ::core::ffi::c_char,
        ),
    );
    if get_callbacks.is_some() {
        cb = get_callbacks.expect("non-null function pointer")();
    }
    if php_zend_type_core::ptr_is_present(cb.is_null()) {
        (*cb).cli_shell_write = None;
        (*cb).cli_shell_ub_write = None;
        (*cb).cli_shell_run = None;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_cli_readline(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Readline Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Readline library\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(rl_library_version.is_null()) {
            rl_library_version
        } else {
            b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"cli.pager\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut cli_readline_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"cli.prompt\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut cli_readline_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\\b \\> \0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
