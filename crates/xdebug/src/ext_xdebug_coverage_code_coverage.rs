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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_index_long(arg: *mut zval, index: zend_ulong, n: zend_long);
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_delete(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_apply(
        h: *mut xdebug_hash,
        user: *mut ::core::ffi::c_void,
        cb: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut xdebug_hash_element,
            ) -> (),
        >,
    );
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_set_create(size: ::core::ffi::c_uint) -> *mut xdebug_set;
    fn xdebug_set_add(set: *mut xdebug_set, position: ::core::ffi::c_uint);
    fn xdebug_set_in_ex(
        set: *mut xdebug_set,
        position: ::core::ffi::c_uint,
        noisy: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_set_free(set: *mut xdebug_set);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_branch_info_create(size: ::core::ffi::c_uint) -> *mut xdebug_branch_info;
    fn xdebug_branch_info_update(
        branch_info: *mut xdebug_branch_info,
        pos: ::core::ffi::c_uint,
        lineno: ::core::ffi::c_uint,
        outidx: ::core::ffi::c_uint,
        jump_pos: ::core::ffi::c_uint,
    );
    fn xdebug_branch_post_process(
        opa: *mut zend_op_array,
        branch_info: *mut xdebug_branch_info,
    );
    fn xdebug_branch_find_paths(branch_info: *mut xdebug_branch_info);
    fn xdebug_branch_info_add_branches_and_paths(
        filename: *mut zend_string,
        function_name: *mut ::core::ffi::c_char,
        branch_info: *mut xdebug_branch_info,
    );
    fn xdebug_branch_info_free(branch_info: *mut xdebug_branch_info);
    fn xdebug_path_new(old_path: *mut xdebug_path) -> *mut xdebug_path;
    fn xdebug_path_free(path: *mut xdebug_path);
    fn xdebug_path_info_ctor() -> *mut xdebug_path_info;
    fn xdebug_path_info_dtor(path_info: *mut xdebug_path_info);
    fn xdebug_path_info_add_path_for_level(
        path_info: *mut xdebug_path_info,
        path: *mut xdebug_path,
        level: ::core::ffi::c_uint,
    );
    fn xdebug_path_info_get_path_for_level(
        path_info: *mut xdebug_path_info,
        level: ::core::ffi::c_uint,
    ) -> *mut xdebug_path;
    fn xdebug_create_key_for_path(path: *mut xdebug_path, str: *mut xdebug_str);
    fn xdebug_branch_info_mark_reached(
        filename: *mut zend_string,
        function_name: *mut ::core::ffi::c_char,
        op_array: *mut zend_op_array,
        opcode_nr: ::core::ffi::c_long,
    );
    fn xdebug_branch_info_mark_end_of_function_reached(
        filename: *mut zend_string,
        function_name: *mut ::core::ffi::c_char,
        key: *mut ::core::ffi::c_char,
        key_len: ::core::ffi::c_int,
    );
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_disable_opcache_optimizer();
    fn xdebug_isset_opcode_handler(opcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xdebug_set_opcode_handler(
        opcode: ::core::ffi::c_int,
        handler: user_opcode_handler_t,
    );
    fn xdebug_register_with_opcode_multi_handler(
        opcode: ::core::ffi::c_int,
        handler: user_opcode_handler_t,
    );
    fn xdebug_call_original_opcode_handler_if_set(
        opcode: ::core::ffi::c_int,
        execute_data: *mut zend_execute_data,
    ) -> ::core::ffi::c_int;
    fn xdebug_get_trait_scope(function: *const ::core::ffi::c_char) -> *mut zend_string;
    fn xdebug_wrap_location_around_function_name(
        prefix: *const ::core::ffi::c_char,
        opa: *mut zend_op_array,
        fname: *mut zend_string,
    ) -> *mut zend_string;
    fn xdebug_wrap_closure_location_around_function_name(
        opa: *mut zend_op_array,
        fname: *mut zend_string,
    ) -> *mut zend_string;
    static mut xdebug_globals: zend_xdebug_globals;
    fn zend_get_resource_handle(
        module_name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_observer_fiber_switch_register(handler: zend_observer_fiber_switch_handler);
    fn xdebug_func_dtor_by_ref(elem: *mut xdebug_func);
    fn xdebug_filter_run_internal(
        fse: *mut function_stack_entry,
        group: ::core::ffi::c_int,
        filtered_flag: *mut ::core::ffi::c_uchar,
        type_0: ::core::ffi::c_int,
        filters: *mut xdebug_llist,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type int32_t = __int32_t;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
>;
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
pub type bucket_compare_func_t = Option<
    unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<
    unsafe extern "C" fn(*mut zend_fiber_transfer) -> (),
>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_bool = bool;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_key {
    pub value: C2RustUnnamed_15,
    pub type_0: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub str_0: C2RustUnnamed_16,
    pub num: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub val: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_uint,
}
pub type xdebug_hash_key = _xdebug_hash_key;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub key: xdebug_hash_key,
}
pub type xdebug_hash_element = _xdebug_hash_element;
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
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_branch {
    pub start_lineno: ::core::ffi::c_uint,
    pub end_lineno: ::core::ffi::c_uint,
    pub end_op: ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
    pub outs_count: ::core::ffi::c_uint,
    pub outs: [::core::ffi::c_int; 64],
    pub outs_hit: [::core::ffi::c_uchar; 64],
}
pub type xdebug_branch = _xdebug_branch;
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
pub struct _xdebug_branch_info {
    pub size: ::core::ffi::c_uint,
    pub entry_points: *mut xdebug_set,
    pub starts: *mut xdebug_set,
    pub ends: *mut xdebug_set,
    pub branches: *mut xdebug_branch,
    pub path_info: xdebug_path_info,
}
pub type xdebug_branch_info = _xdebug_branch_info;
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
    pub profiler: C2RustUnnamed_17,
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
pub struct C2RustUnnamed_17 {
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
    pub branches: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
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
pub struct xdebug_coverage_line {
    pub lineno: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
    pub executable: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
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
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_22,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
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
    pub last_exception_trace: C2RustUnnamed_23,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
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
pub type xdebug_con = _xdebug_con;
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
pub type xdebug_brk_info = _xdebug_brk_info;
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
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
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
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_19,
    pub settings: C2RustUnnamed_24,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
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
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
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
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_function {
    pub name: *mut ::core::ffi::c_char,
    pub branch_info: *mut xdebug_branch_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_fiber_entry {
    pub path_info: *mut xdebug_path_info,
}
pub type zend_observer_fiber_switch_handler = Option<
    unsafe extern "C" fn(*mut zend_fiber_context, *mut zend_fiber_context) -> (),
>;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 25 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_GOTO: ::core::ffi::c_int = 253 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SUB: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MUL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_DIV: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_BOOL_NOT: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_JMP: ::core::ffi::c_int = 42 as ::core::ffi::c_int;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43 as ::core::ffi::c_int;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44 as ::core::ffi::c_int;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47 as ::core::ffi::c_int;
pub const ZEND_CASE: ::core::ffi::c_int = 48 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const ZEND_BOOL: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55 as ::core::ffi::c_int;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56 as ::core::ffi::c_int;
pub const ZEND_INIT_FCALL_BY_NAME: ::core::ffi::c_int = 59;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_RECV_INIT: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66 as ::core::ffi::c_int;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67 as ::core::ffi::c_int;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77 as ::core::ffi::c_int;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_R: ::core::ffi::c_int = 81 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_W: ::core::ffi::c_int = 85 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_FUNC_ARG: ::core::ffi::c_int = 94 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_UNSET: ::core::ffi::c_int = 97 as ::core::ffi::c_int;
pub const ZEND_FETCH_CONSTANT: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const ZEND_EXT_FCALL_BEGIN: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const ZEND_EXT_NOP: ::core::ffi::c_int = 104 as ::core::ffi::c_int;
pub const ZEND_TICKS: ::core::ffi::c_int = 105 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const ZEND_THROW: ::core::ffi::c_int = 108 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS: ::core::ffi::c_int = 109 as ::core::ffi::c_int;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ZEND_INIT_METHOD_CALL: ::core::ffi::c_int = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: ::core::ffi::c_int = 113;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL_EX: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117 as ::core::ffi::c_int;
pub const ZEND_INIT_USER_CALL: ::core::ffi::c_int = 118;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125 as ::core::ffi::c_int;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_INIT_DYNAMIC_CALL: ::core::ffi::c_int = 128;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_INSTANCEOF: ::core::ffi::c_int = 138 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_CREATE: ::core::ffi::c_int = 139 as ::core::ffi::c_int;
pub const ZEND_DECLARE_LAMBDA_FUNCTION: ::core::ffi::c_int = 142 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CLASS: ::core::ffi::c_int = 144 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CLASS_DELAYED: ::core::ffi::c_int = 145 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_PROP_OBJ: ::core::ffi::c_int = 148 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162 as ::core::ffi::c_int;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163 as ::core::ffi::c_int;
pub const ZEND_RECV_VARIADIC: ::core::ffi::c_int = 164 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_FUNC_ARG: ::core::ffi::c_int = 177
    as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_CONSTANT: ::core::ffi::c_int = 181 as ::core::ffi::c_int;
pub const ZEND_BIND_LEXICAL: ::core::ffi::c_int = 182 as ::core::ffi::c_int;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183 as ::core::ffi::c_int;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_1: ::core::ffi::c_int = 205 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_2: ::core::ffi::c_int = 206 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207 as ::core::ffi::c_int;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208 as ::core::ffi::c_int;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: ::core::ffi::c_int = 209;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
            (*arg).value.arr as *mut HashTable,
            index,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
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
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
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
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_sort(
    mut ht: *mut HashTable,
    mut compare_func: bucket_compare_func_t,
    mut renumber: bool,
) {
    zend_hash_sort_ex(
        ht,
        Some(
            zend_sort
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                    compare_func_t,
                    swap_func_t,
                ) -> (),
        ),
        compare_func,
        renumber,
    );
}
pub const ZEND_USER_OPCODE_CONTINUE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_JMP_NOT_SET: ::core::ffi::c_int = INT_MAX - 1 as ::core::ffi::c_int;
pub const XDEBUG_JMP_EXIT: ::core::ffi::c_int = INT_MAX - 2 as ::core::ffi::c_int;
pub const XDEBUG_BRANCH_MAX_OUTS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const XFUNC_NORMAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XFUNC_MEMBER: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const XFUNC_MAIN: ::core::ffi::c_int = 0x15 as ::core::ffi::c_int;
pub const XDEBUG_CC_OPTION_UNUSED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_CC_OPTION_DEAD_CODE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_CC_OPTION_BRANCH_CHECK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[no_mangle]
pub static mut zend_xdebug_filter_offset: ::core::ffi::c_int = -(1
    as ::core::ffi::c_int);
#[no_mangle]
pub static mut zend_xdebug_cc_run_offset: ::core::ffi::c_int = -(1
    as ::core::ffi::c_int);
unsafe extern "C" fn xdebug_coverage_line_dtor(mut data: *mut ::core::ffi::c_void) {
    let mut line: *mut xdebug_coverage_line = data as *mut xdebug_coverage_line;
    free(line as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_file_ctor(
    mut filename: *mut zend_string,
) -> *mut xdebug_coverage_file {
    let mut file: *mut xdebug_coverage_file = ::core::ptr::null_mut::<
        xdebug_coverage_file,
    >();
    file = malloc(::core::mem::size_of::<xdebug_coverage_file>() as size_t)
        as *mut xdebug_coverage_file;
    (*file).name = zend_string_copy(filename as *mut zend_string) as *mut zend_string;
    (*file).lines = xdebug_hash_alloc(
        128 as ::core::ffi::c_int,
        Some(
            xdebug_coverage_line_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    (*file).functions = xdebug_hash_alloc(
        128 as ::core::ffi::c_int,
        Some(
            xdebug_coverage_function_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    (*file).has_branch_info = 0 as ::core::ffi::c_int;
    return file;
}
unsafe extern "C" fn xdebug_coverage_file_dtor(mut data: *mut ::core::ffi::c_void) {
    let mut file: *mut xdebug_coverage_file = data as *mut xdebug_coverage_file;
    xdebug_hash_destroy((*file).lines);
    xdebug_hash_destroy((*file).functions);
    zend_string_release((*file).name as *mut zend_string);
    free(file as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_function_ctor(
    mut function_name: *mut ::core::ffi::c_char,
) -> *mut xdebug_coverage_function {
    let mut function: *mut xdebug_coverage_function = ::core::ptr::null_mut::<
        xdebug_coverage_function,
    >();
    function = malloc(::core::mem::size_of::<xdebug_coverage_function>() as size_t)
        as *mut xdebug_coverage_function;
    (*function).name = strdup(function_name);
    (*function).branch_info = ::core::ptr::null_mut::<xdebug_branch_info>();
    return function;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_function_dtor(
    mut data: *mut ::core::ffi::c_void,
) {
    let mut function: *mut xdebug_coverage_function = data
        as *mut xdebug_coverage_function;
    if !(*function).branch_info.is_null() {
        xdebug_branch_info_free((*function).branch_info);
    }
    free((*function).name as *mut ::core::ffi::c_void);
    free(function as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn xdebug_func_format(
    mut buffer: *mut ::core::ffi::c_char,
    mut buffer_size: size_t,
    mut func: *mut xdebug_func,
) {
    if (*func).type_0 == XFUNC_NORMAL {
        let mut len: ::core::ffi::c_int = (*(*func).function).len as ::core::ffi::c_int;
        if !((len + 1 as ::core::ffi::c_int) as size_t > buffer_size) {
            memcpy(
                buffer as *mut ::core::ffi::c_void,
                &raw mut (*(*func).function).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                len as size_t,
            );
            *buffer.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
            return;
        }
    } else if (*func).type_0 == XFUNC_MEMBER {
        let mut func_len: ::core::ffi::c_int = (*(*func).function).len
            as ::core::ffi::c_int;
        let mut len_0: ::core::ffi::c_int = (*(*func).object_class)
            .len
            .wrapping_add(2 as size_t)
            .wrapping_add(func_len as size_t) as ::core::ffi::c_int;
        if !((len_0 + 1 as ::core::ffi::c_int) as size_t > buffer_size) {
            memcpy(
                buffer as *mut ::core::ffi::c_void,
                &raw mut (*(*func).object_class).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*(*func).object_class).len,
            );
            memcpy(
                buffer.offset((*(*func).object_class).len as isize)
                    as *mut ::core::ffi::c_void,
                b"->\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                2 as size_t,
            );
            memcpy(
                buffer
                    .offset((*(*func).object_class).len as isize)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut (*(*func).function).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                func_len as size_t,
            );
            *buffer.offset(len_0 as isize) = '\0' as i32 as ::core::ffi::c_char;
            return;
        }
    }
    memcpy(
        buffer as *mut ::core::ffi::c_void,
        b"?\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        1 as size_t,
    );
    *buffer.offset(1 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
}
unsafe extern "C" fn xdebug_build_fname_from_oparray(
    mut tmp: *mut xdebug_func,
    mut opa: *mut zend_op_array,
) {
    let mut wrapped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    memset(
        tmp as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xdebug_func>() as size_t,
    );
    if !(*opa).function_name.is_null() {
        if php_zend_type_core::flags_any_set((*opa).fn_flags, ZEND_ACC_CLOSURE as uint32_t) {
            (*tmp).function = xdebug_wrap_closure_location_around_function_name(
                opa,
                (*opa).function_name,
            );
            wrapped = 1 as ::core::ffi::c_int;
        } else if php_zend_type_core::flags_any_set((*opa).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
            || !(*opa).scope.is_null()
                && php_zend_type_core::flags_any_set((*(*opa).scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
        {
            (*tmp).function = xdebug_wrap_location_around_function_name(
                b"trait-method\0" as *const u8 as *const ::core::ffi::c_char,
                opa,
                (*opa).function_name,
            );
            wrapped = 1 as ::core::ffi::c_int;
        } else {
            (*tmp).function = zend_string_copy((*opa).function_name as *mut zend_string)
                as *mut zend_string;
        }
    } else {
        (*tmp).function = zend_string_init(
            b"{main}\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"{main}\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*tmp).type_0 = XFUNC_MAIN;
    }
    if !(*opa).scope.is_null() && wrapped == 0 {
        (*tmp).type_0 = XFUNC_MEMBER;
        (*tmp).object_class = zend_string_copy((*(*opa).scope).name as *mut zend_string)
            as *mut zend_string;
    } else {
        (*tmp).type_0 = XFUNC_NORMAL;
    };
}
unsafe extern "C" fn xdebug_print_opcode_info(
    mut execute_data: *mut zend_execute_data,
    mut cur_opcode: *const zend_op,
) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut func_info: xdebug_func = _xdebug_func {
        object_class: ::core::ptr::null_mut::<zend_string>(),
        scope_class: ::core::ptr::null_mut::<zend_string>(),
        function: ::core::ptr::null_mut::<zend_string>(),
        include_filename: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        internal: 0,
    };
    let mut function_name: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut opnr: ::core::ffi::c_long = (*execute_data)
        .opline
        .offset_from((*(*execute_data).func).op_array.opcodes) as ::core::ffi::c_long;
    xdebug_build_fname_from_oparray(&raw mut func_info, op_array);
    xdebug_func_format(
        &raw mut function_name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        &raw mut func_info,
    );
    if !func_info.object_class.is_null() {
        zend_string_release(func_info.object_class as *mut zend_string);
    }
    if !func_info.scope_class.is_null() {
        zend_string_release(func_info.scope_class as *mut zend_string);
    }
    if !func_info.function.is_null() {
        zend_string_release(func_info.function as *mut zend_string);
    }
    xdebug_branch_info_mark_reached(
        (*op_array).filename,
        &raw mut function_name as *mut ::core::ffi::c_char,
        op_array,
        opnr,
    );
}
unsafe extern "C" fn xdebug_check_branch_entry_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut cur_opcode: *const zend_op = (*execute_data).opline;
    if (*op_array)
        .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset as usize]
        .is_null()
        && xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int
            != 0
    {
        xdebug_print_opcode_info(execute_data, cur_opcode);
    }
    return xdebug_call_original_opcode_handler_if_set(
        (*cur_opcode).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
unsafe extern "C" fn xdebug_count_line(
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
    mut executable: ::core::ffi::c_int,
    mut deadcode: ::core::ffi::c_int,
) {
    let mut file: *mut xdebug_coverage_file = ::core::ptr::null_mut::<
        xdebug_coverage_file,
    >();
    let mut line: *mut xdebug_coverage_line = ::core::ptr::null_mut::<
        xdebug_coverage_line,
    >();
    if !xdebug_globals.globals.coverage.previous_filename.is_null()
        && zend_string_equals(
            xdebug_globals.globals.coverage.previous_filename,
            filename,
        ) as ::core::ffi::c_int != 0
    {
        file = xdebug_globals.globals.coverage.previous_file;
    } else {
        if xdebug_hash_extended_find(
            xdebug_globals.globals.coverage.code_coverage_info,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            (*filename).len as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut file as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        ) == 0
        {
            file = xdebug_coverage_file_ctor(filename);
            xdebug_hash_add_or_update(
                xdebug_globals.globals.coverage.code_coverage_info,
                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                (*filename).len as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                file as *const ::core::ffi::c_void,
            );
        }
        if !xdebug_globals.globals.coverage.previous_filename.is_null() {
            zend_string_release(
                xdebug_globals.globals.coverage.previous_filename as *mut zend_string,
            );
        }
        xdebug_globals.globals.coverage.previous_filename = zend_string_copy(
            (*file).name as *mut zend_string,
        ) as *mut zend_string;
        xdebug_globals.globals.coverage.previous_file = file;
    }
    if xdebug_hash_extended_find(
        (*file).lines,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_uint,
        lineno as ::core::ffi::c_ulong,
        &raw mut line as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) == 0
    {
        line = malloc(::core::mem::size_of::<xdebug_coverage_line>() as size_t)
            as *mut xdebug_coverage_line;
        (*line).lineno = lineno;
        (*line).count = 0 as ::core::ffi::c_int;
        (*line).executable = 0 as ::core::ffi::c_int;
        xdebug_hash_add_or_update(
            (*file).lines,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_uint,
            lineno as ::core::ffi::c_ulong,
            line as *const ::core::ffi::c_void,
        );
    }
    if executable != 0 {
        if (*line).executable != 1 as ::core::ffi::c_int && deadcode != 0 {
            (*line).executable = 2 as ::core::ffi::c_int;
        } else {
            (*line).executable = 1 as ::core::ffi::c_int;
        }
    } else {
        (*line).count += 1;
    };
}
unsafe extern "C" fn xdebug_common_override_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut cur_opcode: *const zend_op = (*execute_data).opline;
    if (*op_array)
        .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset as usize]
        .is_null()
        && xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int
            != 0
    {
        let mut lineno: ::core::ffi::c_int = 0;
        lineno = (*cur_opcode).lineno as ::core::ffi::c_int;
        xdebug_print_opcode_info(execute_data, cur_opcode);
        xdebug_count_line(
            (*op_array).filename,
            lineno,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    return xdebug_call_original_opcode_handler_if_set(
        (*cur_opcode).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
unsafe extern "C" fn xdebug_coverage_include_or_eval_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut opline: *const zend_op = (*execute_data).opline;
    xdebug_coverage_record_if_active(execute_data, op_array);
    return xdebug_call_original_opcode_handler_if_set(
        (*opline).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
unsafe extern "C" fn prefill_from_opcode(
    mut filename: *mut zend_string,
    mut opcode: zend_op,
    mut deadcode: ::core::ffi::c_int,
) {
    if opcode.opcode as ::core::ffi::c_int != ZEND_NOP
        && opcode.opcode as ::core::ffi::c_int != ZEND_EXT_NOP
        && opcode.opcode as ::core::ffi::c_int != ZEND_RECV
        && opcode.opcode as ::core::ffi::c_int != ZEND_RECV_INIT
        && opcode.opcode as ::core::ffi::c_int != ZEND_OP_DATA
        && opcode.opcode as ::core::ffi::c_int != ZEND_TICKS
        && opcode.opcode as ::core::ffi::c_int != ZEND_FAST_CALL
        && opcode.opcode as ::core::ffi::c_int != ZEND_RECV_VARIADIC
        && opcode.opcode as ::core::ffi::c_int != ZEND_FREE
    {
        xdebug_count_line(
            filename,
            opcode.lineno as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            deadcode,
        );
    }
}
unsafe extern "C" fn xdebug_find_jumps(
    mut opa: *mut zend_op_array,
    mut position: ::core::ffi::c_uint,
    mut jump_count: *mut size_t,
    mut jumps: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut opcode: zend_op = *(*opa).opcodes.offset(position as isize);
    if opcode.opcode as ::core::ffi::c_int == ZEND_JMP {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = (opcode.op1.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jump_count = 1 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_JMPZ
        || opcode.opcode as ::core::ffi::c_int == ZEND_JMPNZ
        || opcode.opcode as ::core::ffi::c_int == ZEND_JMPZ_EX
        || opcode.opcode as ::core::ffi::c_int == ZEND_JMPNZ_EX
    {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        *jumps.offset(1 as ::core::ffi::c_int as isize) = (opcode.op2.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jump_count = 2 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_FE_FETCH_R
        || opcode.opcode as ::core::ffi::c_int == ZEND_FE_FETCH_RW
    {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        *jumps.offset(1 as ::core::ffi::c_int as isize) = (position as usize)
            .wrapping_add(
                (opcode.extended_value as usize)
                    .wrapping_div(::core::mem::size_of::<zend_op>() as usize),
            ) as ::core::ffi::c_int;
        *jump_count = 2 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_FE_RESET_R
        || opcode.opcode as ::core::ffi::c_int == ZEND_FE_RESET_RW
    {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        *jumps.offset(1 as ::core::ffi::c_int as isize) = (opcode.op2.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jump_count = 2 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_CATCH {
        *jump_count = 2 as size_t;
        *jumps.offset(0 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        if php_zend_type_core::flags_are_clear(opcode.extended_value, ZEND_LAST_CATCH as uint32_t) {
            *jumps.offset(1 as ::core::ffi::c_int as isize) = (opcode.op2.jmp_offset
                as int32_t as usize)
                .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
                .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
            if *jumps.offset(1 as ::core::ffi::c_int as isize)
                == *jumps.offset(0 as ::core::ffi::c_int as isize)
            {
                *jumps.offset(1 as ::core::ffi::c_int as isize) = XDEBUG_JMP_NOT_SET;
                *jump_count = 1 as size_t;
            }
        } else {
            *jumps.offset(1 as ::core::ffi::c_int as isize) = XDEBUG_JMP_EXIT;
        }
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_GOTO {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = (opcode.op1.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jump_count = 1 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_FAST_CALL {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = (opcode.op1.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jumps.offset(1 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        *jump_count = 2 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_FAST_RET {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = XDEBUG_JMP_EXIT;
        *jump_count = 1 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_JMP_FRAMELESS {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = position
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        *jumps.offset(1 as ::core::ffi::c_int as isize) = (opcode.op2.jmp_offset
            as int32_t as usize)
            .wrapping_div(::core::mem::size_of::<zend_op>() as usize)
            .wrapping_add(position as usize) as int32_t as ::core::ffi::c_int;
        *jump_count = 2 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_GENERATOR_RETURN
        || opcode.opcode as ::core::ffi::c_int == ZEND_THROW
        || opcode.opcode as ::core::ffi::c_int == ZEND_MATCH_ERROR
        || opcode.opcode as ::core::ffi::c_int == ZEND_RETURN
    {
        *jumps.offset(0 as ::core::ffi::c_int as isize) = XDEBUG_JMP_EXIT;
        *jump_count = 1 as size_t;
        return 1 as ::core::ffi::c_int;
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_INIT_FCALL {
        let mut func_name: *mut zval = ((*opa).opcodes.offset(position as isize)
            as *mut zend_op as *mut ::core::ffi::c_char)
            .offset(opcode.op2.constant as int32_t as isize) as *mut zval;
        if zend_string_equals_cstr(
            (*func_name).value.ptr as *const zend_string,
            b"exit\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut start: uint32_t = (position as uint32_t).wrapping_add(1 as uint32_t);
            loop {
                match (*(*opa).opcodes.offset(start as isize)).opcode
                    as ::core::ffi::c_int
                {
                    ZEND_INIT_FCALL
                    | ZEND_INIT_FCALL_BY_NAME
                    | ZEND_INIT_NS_FCALL_BY_NAME
                    | ZEND_INIT_DYNAMIC_CALL
                    | ZEND_INIT_USER_CALL
                    | ZEND_INIT_METHOD_CALL
                    | ZEND_INIT_STATIC_METHOD_CALL
                    | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL
                    | ZEND_NEW => {
                        level += 1;
                    }
                    ZEND_DO_FCALL
                    | ZEND_DO_FCALL_BY_NAME
                    | ZEND_DO_ICALL
                    | ZEND_DO_UCALL => {
                        if level == 0 as ::core::ffi::c_int {
                            break;
                        }
                        level -= 1;
                    }
                    _ => {}
                }
                start = start.wrapping_add(1);
            }
            *jumps.offset(0 as ::core::ffi::c_int as isize) = XDEBUG_JMP_EXIT;
            *jump_count = 1 as size_t;
            return 1 as ::core::ffi::c_int;
        }
    } else if opcode.opcode as ::core::ffi::c_int == ZEND_MATCH
        || opcode.opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
        || opcode.opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
    {
        let mut array_value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
        array_value = ((*opa).opcodes.offset(position as isize) as *mut zend_op
            as *mut ::core::ffi::c_char)
            .offset(opcode.op2.constant as int32_t as isize) as *mut zval;
        myht = (*array_value).value.arr as *mut HashTable;
        let mut __ht: *const HashTable = myht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                val = _z;
                if *jump_count
                    < (XDEBUG_BRANCH_MAX_OUTS - 2 as ::core::ffi::c_int) as size_t
                {
                    *jumps.offset(*jump_count as isize) = (position as usize)
                        .wrapping_add(
                            ((*val).value.lval as usize)
                                .wrapping_div(::core::mem::size_of::<zend_op>() as usize),
                        ) as ::core::ffi::c_int;
                    *jump_count = (*jump_count).wrapping_add(1);
                }
            }
            _count = _count.wrapping_sub(1);
        }
        *jumps.offset(*jump_count as isize) = (position as usize)
            .wrapping_add(
                (opcode.extended_value as usize)
                    .wrapping_div(::core::mem::size_of::<zend_op>() as usize),
            ) as ::core::ffi::c_int;
        *jump_count = (*jump_count).wrapping_add(1);
        if opcode.opcode as ::core::ffi::c_int != ZEND_MATCH {
            *jumps.offset(*jump_count as isize) = position
                .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
            *jump_count = (*jump_count).wrapping_add(1);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_analyse_branch(
    mut opa: *mut zend_op_array,
    mut position: ::core::ffi::c_uint,
    mut set: *mut xdebug_set,
    mut branch_info: *mut xdebug_branch_info,
) {
    if !branch_info.is_null() {
        xdebug_set_add((*branch_info).starts, position);
        (*(*branch_info).branches.offset(position as isize)).start_lineno = (*(*opa)
            .opcodes
            .offset(position as isize))
            .lineno as ::core::ffi::c_uint;
    }
    if xdebug_set_in_ex(set, position, 1 as ::core::ffi::c_int) != 0 {
        return;
    }
    xdebug_set_add(set, position);
    while (position as uint32_t) < (*opa).last {
        let mut jump_count: size_t = 0 as size_t;
        let mut jumps: [::core::ffi::c_int; 64] = [0; 64];
        let mut i: size_t = 0;
        if xdebug_find_jumps(
            opa,
            position,
            &raw mut jump_count,
            &raw mut jumps as *mut ::core::ffi::c_int,
        ) != 0
        {
            i = 0 as size_t;
            while i < jump_count {
                if jumps[i as usize] == XDEBUG_JMP_EXIT
                    || jumps[i as usize] != XDEBUG_JMP_NOT_SET
                {
                    if !branch_info.is_null() {
                        xdebug_branch_info_update(
                            branch_info,
                            position,
                            (*(*opa).opcodes.offset(position as isize)).lineno
                                as ::core::ffi::c_uint,
                            i as ::core::ffi::c_uint,
                            jumps[i as usize] as ::core::ffi::c_uint,
                        );
                    }
                    if jumps[i as usize] != XDEBUG_JMP_EXIT {
                        xdebug_analyse_branch(
                            opa,
                            jumps[i as usize] as ::core::ffi::c_uint,
                            set,
                            branch_info,
                        );
                    }
                }
                i = i.wrapping_add(1);
            }
            break;
        } else if (*(*opa).opcodes.offset(position as isize)).opcode
            as ::core::ffi::c_int == ZEND_THROW
        {
            if !branch_info.is_null() {
                xdebug_set_add((*branch_info).ends, position);
                (*(*branch_info).branches.offset(position as isize)).start_lineno = (*(*opa)
                    .opcodes
                    .offset(position as isize))
                    .lineno as ::core::ffi::c_uint;
            }
            break;
        } else if (*(*opa).opcodes.offset(position as isize)).opcode
            as ::core::ffi::c_int == ZEND_RETURN
            || (*(*opa).opcodes.offset(position as isize)).opcode as ::core::ffi::c_int
                == ZEND_RETURN_BY_REF
        {
            if !branch_info.is_null() {
                xdebug_set_add((*branch_info).ends, position);
                (*(*branch_info).branches.offset(position as isize)).start_lineno = (*(*opa)
                    .opcodes
                    .offset(position as isize))
                    .lineno as ::core::ffi::c_uint;
            }
            break;
        } else {
            position = position.wrapping_add(1);
            xdebug_set_add(set, position);
        }
    }
}
unsafe extern "C" fn xdebug_analyse_oparray(
    mut opa: *mut zend_op_array,
    mut set: *mut xdebug_set,
    mut branch_info: *mut xdebug_branch_info,
) {
    let mut position: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (position as uint32_t) < (*opa).last {
        if position == 0 as ::core::ffi::c_uint {
            xdebug_analyse_branch(opa, position, set, branch_info);
            if !branch_info.is_null() {
                xdebug_set_add((*branch_info).entry_points, position);
            }
        } else if (*(*opa).opcodes.offset(position as isize)).opcode
            as ::core::ffi::c_int == ZEND_CATCH
        {
            xdebug_analyse_branch(opa, position, set, branch_info);
            if !branch_info.is_null() {
                xdebug_set_add((*branch_info).entry_points, position);
            }
        }
        position = position.wrapping_add(1);
    }
    if !branch_info.is_null() {
        xdebug_set_add(
            (*branch_info).ends,
            ((*opa).last as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint),
        );
        (*(*branch_info)
            .branches
            .offset((*opa).last.wrapping_sub(1 as uint32_t) as isize))
            .start_lineno = (*(*opa)
            .opcodes
            .offset((*opa).last.wrapping_sub(1 as uint32_t) as isize))
            .lineno as ::core::ffi::c_uint;
    }
}
unsafe extern "C" fn prefill_from_oparray(
    mut filename: *mut zend_string,
    mut op_array: *mut zend_op_array,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut set: *mut xdebug_set = ::core::ptr::null_mut::<xdebug_set>();
    let mut branch_info: *mut xdebug_branch_info = ::core::ptr::null_mut::<
        xdebug_branch_info,
    >();
    (*op_array)
        .reserved[xdebug_globals.globals.coverage.dead_code_analysis_tracker_offset
        as usize] = xdebug_globals.globals.coverage.dead_code_last_start_id
        as *mut ::core::ffi::c_void;
    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
        return;
    }
    if !(*op_array)
        .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset as usize]
        .is_null()
    {
        return;
    }
    if xdebug_globals.globals.coverage.code_coverage_dead_code_analysis
        as ::core::ffi::c_int != 0
        && php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t)
    {
        set = xdebug_set_create((*op_array).last as ::core::ffi::c_uint);
        if xdebug_globals.globals.coverage.code_coverage_branch_check {
            branch_info = xdebug_branch_info_create(
                (*op_array).last as ::core::ffi::c_uint,
            );
        }
        xdebug_analyse_oparray(op_array, set, branch_info);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as uint32_t) < (*op_array).last {
        let mut opcode: zend_op = *(*op_array).opcodes.offset(i as isize);
        prefill_from_opcode(
            filename,
            opcode,
            if !set.is_null() {
                (xdebug_set_in_ex(set, i, 1 as ::core::ffi::c_int) == 0)
                    as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            },
        );
        i = i.wrapping_add(1);
    }
    if !set.is_null() {
        xdebug_set_free(set);
    }
    if !branch_info.is_null() {
        let mut function_name: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut func_info: xdebug_func = _xdebug_func {
            object_class: ::core::ptr::null_mut::<zend_string>(),
            scope_class: ::core::ptr::null_mut::<zend_string>(),
            function: ::core::ptr::null_mut::<zend_string>(),
            include_filename: ::core::ptr::null_mut::<zend_string>(),
            type_0: 0,
            internal: 0,
        };
        xdebug_build_fname_from_oparray(&raw mut func_info, op_array);
        xdebug_func_format(
            &raw mut function_name as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            &raw mut func_info,
        );
        if !func_info.object_class.is_null() {
            zend_string_release(func_info.object_class as *mut zend_string);
        }
        if !func_info.scope_class.is_null() {
            zend_string_release(func_info.scope_class as *mut zend_string);
        }
        if !func_info.function.is_null() {
            zend_string_release(func_info.function as *mut zend_string);
        }
        xdebug_branch_post_process(op_array, branch_info);
        xdebug_branch_find_paths(branch_info);
        xdebug_branch_info_add_branches_and_paths(
            filename,
            &raw mut function_name as *mut ::core::ffi::c_char,
            branch_info,
        );
    }
    if (*op_array).num_dynamic_func_defs == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as uint32_t) < (*op_array).num_dynamic_func_defs {
        prefill_from_oparray(
            filename,
            *(*op_array).dynamic_func_defs.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn prefill_from_function_table(
    mut opa: *mut zend_op_array,
) -> ::core::ffi::c_int {
    if (*opa).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        if ((*opa)
            .reserved[xdebug_globals.globals.coverage.dead_code_analysis_tracker_offset
            as usize] as ::core::ffi::c_long)
            < xdebug_globals.globals.coverage.dead_code_last_start_id
        {
            prefill_from_oparray((*opa).filename, opa);
        }
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn prefill_from_class_table(
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        let mut val: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
        let mut __ht: *const HashTable = &raw mut (*ce).function_table;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while _count > 0 as uint32_t {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                val = (*_z).value.ptr as *mut zend_op_array;
                prefill_from_function_table(val);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn xdebug_prefill_code_coverage(mut op_array: *mut zend_op_array) {
    let mut function_op_array: *mut zend_op_array = ::core::ptr::null_mut::<
        zend_op_array,
    >();
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    if ((*op_array)
        .reserved[xdebug_globals.globals.coverage.dead_code_analysis_tracker_offset
        as usize] as ::core::ffi::c_long)
        < xdebug_globals.globals.coverage.dead_code_last_start_id
    {
        prefill_from_oparray((*op_array).filename, op_array);
    }
    let mut __ht: *const HashTable = compiler_globals.function_table;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    while _idx > 0 as uint32_t {
        _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            function_op_array = (*_z).value.ptr as *mut zend_op_array;
            if _idx as size_t == xdebug_globals.globals.coverage.prefill_function_count {
                break;
            }
            prefill_from_function_table(function_op_array);
        }
        _idx = _idx.wrapping_sub(1);
    }
    xdebug_globals.globals.coverage.prefill_function_count = (*compiler_globals
        .function_table)
        .nNumUsed as size_t;
    let mut __ht_0: *const HashTable = compiler_globals.class_table;
    let mut _idx_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
    while _idx_0 > 0 as uint32_t {
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(-(_size_0 as isize))
            as *mut zval;
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            class_entry = (*_z_0).value.ptr as *mut zend_class_entry;
            if _idx_0 as size_t == xdebug_globals.globals.coverage.prefill_class_count {
                break;
            }
            prefill_from_class_table(class_entry);
        }
        _idx_0 = _idx_0.wrapping_sub(1);
    }
    xdebug_globals.globals.coverage.prefill_class_count = (*compiler_globals.class_table)
        .nNumUsed as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_code_coverage_start_of_function(
    mut op_array: *mut zend_op_array,
    mut function_name: *mut ::core::ffi::c_char,
) {
    let mut path: *mut xdebug_path = xdebug_path_new(
        ::core::ptr::null_mut::<xdebug_path>(),
    );
    let mut orig_size: ::core::ffi::c_int = xdebug_globals.globals.coverage.branches.size
        as ::core::ffi::c_int;
    xdebug_prefill_code_coverage(op_array);
    xdebug_path_info_add_path_for_level(
        xdebug_globals.globals.coverage.paths_stack,
        path,
        (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_uint,
    );
    if orig_size == 0 as ::core::ffi::c_int
        || (*xdebug_globals.globals.base.stack).count >= orig_size as size_t
    {
        let mut i: size_t = 0 as size_t;
        xdebug_globals.globals.coverage.branches.size = (*xdebug_globals
            .globals
            .base
            .stack)
            .count
            .wrapping_add(32 as size_t) as ::core::ffi::c_uint;
        xdebug_globals.globals.coverage.branches.last_branch_nr = realloc(
            xdebug_globals.globals.coverage.branches.last_branch_nr
                as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(xdebug_globals.globals.coverage.branches.size as size_t),
        ) as *mut ::core::ffi::c_int;
        i = orig_size as size_t;
        while i < xdebug_globals.globals.coverage.branches.size as size_t {
            *xdebug_globals
                .globals
                .coverage
                .branches
                .last_branch_nr
                .offset(i as isize) = -(1 as ::core::ffi::c_int);
            i = i.wrapping_add(1);
        }
    }
    *xdebug_globals
        .globals
        .coverage
        .branches
        .last_branch_nr
        .offset((*xdebug_globals.globals.base.stack).count as isize) = -(1
        as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_code_coverage_end_of_function(
    mut op_array: *mut zend_op_array,
    mut filename: *mut zend_string,
    mut function_name: *mut ::core::ffi::c_char,
) {
    let mut str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut path: *mut xdebug_path = xdebug_path_info_get_path_for_level(
        xdebug_globals.globals.coverage.paths_stack,
        (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_uint,
    );
    if path.is_null() {
        return;
    }
    if !(*path).elements.is_null() {
        xdebug_create_key_for_path(path, &raw mut str);
        xdebug_branch_info_mark_end_of_function_reached(
            filename,
            function_name,
            str.d,
            str.l as ::core::ffi::c_int,
        );
        free(str.d as *mut ::core::ffi::c_void);
    }
    xdebug_path_free(path);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_code_coverage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut options: zend_long = 0 as zend_long;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_WARNING,
            b"Code coverage needs to be enabled in php.ini by setting 'xdebug.mode' to 'coverage'\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    xdebug_globals.globals.coverage.code_coverage_unused = php_zend_type_core::flags_any_set(options, XDEBUG_CC_OPTION_UNUSED as zend_long);
    xdebug_globals.globals.coverage.code_coverage_dead_code_analysis = php_zend_type_core::flags_any_set(options, XDEBUG_CC_OPTION_DEAD_CODE as zend_long);
    xdebug_globals.globals.coverage.code_coverage_branch_check = php_zend_type_core::flags_any_set(options, XDEBUG_CC_OPTION_BRANCH_CHECK as zend_long);
    xdebug_globals.globals.coverage.code_coverage_active = 1 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_code_coverage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut cleanup: zend_bool = 1 as ::core::ffi::c_int != 0;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut cleanup,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !xdebug_globals.globals.coverage.code_coverage_active {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if cleanup {
        if !xdebug_globals.globals.coverage.previous_filename.is_null() {
            zend_string_release(
                xdebug_globals.globals.coverage.previous_filename as *mut zend_string,
            );
        }
        xdebug_globals.globals.coverage.previous_filename = ::core::ptr::null_mut::<
            zend_string,
        >();
        xdebug_globals.globals.coverage.previous_file = ::core::ptr::null_mut::<
            xdebug_coverage_file,
        >();
        if !xdebug_globals.globals.coverage.previous_mark_filename.is_null() {
            zend_string_release(
                xdebug_globals.globals.coverage.previous_mark_filename
                    as *mut zend_string,
            );
        }
        xdebug_globals.globals.coverage.previous_mark_filename = ::core::ptr::null_mut::<
            zend_string,
        >();
        xdebug_globals.globals.coverage.previous_mark_file = ::core::ptr::null_mut::<
            xdebug_coverage_file,
        >();
        xdebug_hash_destroy(xdebug_globals.globals.coverage.code_coverage_info);
        xdebug_globals.globals.coverage.code_coverage_info = xdebug_hash_alloc(
            32 as ::core::ffi::c_int,
            Some(
                xdebug_coverage_file_dtor
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        );
        xdebug_globals.globals.coverage.dead_code_last_start_id += 1;
    }
    xdebug_globals.globals.coverage.code_coverage_active = 0 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn xdebug_lineno_cmp(
    mut f: *mut Bucket,
    mut s: *mut Bucket,
) -> ::core::ffi::c_int {
    if (*f).h < (*s).h {
        return -(1 as ::core::ffi::c_int)
    } else if (*f).h > (*s).h {
        return 1 as ::core::ffi::c_int
    } else {
        return 0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn add_line(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
) {
    let mut line: *mut xdebug_coverage_line = (*e).ptr as *mut xdebug_coverage_line;
    let mut retval: *mut zval = ret as *mut zval;
    if (*line).executable != 0 && (*line).count == 0 as ::core::ffi::c_int {
        add_index_long(
            retval,
            (*line).lineno as zend_ulong,
            -(*line).executable as zend_long,
        );
    } else {
        add_index_long(retval, (*line).lineno as zend_ulong, 1 as zend_long);
    };
}
unsafe extern "C" fn add_branches(
    mut retval: *mut zval,
    mut branch_info: *mut xdebug_branch_info,
) {
    let mut branches: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut branch: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut out: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut out_hit: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_uint = 0;
    branches = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = branches;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while i < (*(*branch_info).starts).size {
        if xdebug_set_in_ex((*branch_info).starts, i, 1 as ::core::ffi::c_int) != 0 {
            let mut j: size_t = 0 as size_t;
            branch = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
                as *mut zval;
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = branch;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                branch,
                b"op_start\0" as *const u8 as *const ::core::ffi::c_char,
                i as zend_long,
            );
            add_assoc_long(
                branch,
                b"op_end\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*branch_info).branches.offset(i as isize)).end_op as zend_long,
            );
            add_assoc_long(
                branch,
                b"line_start\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*branch_info).branches.offset(i as isize)).start_lineno as zend_long,
            );
            add_assoc_long(
                branch,
                b"line_end\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*branch_info).branches.offset(i as isize)).end_lineno as zend_long,
            );
            add_assoc_long(
                branch,
                b"hit\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*branch_info).branches.offset(i as isize)).hit as zend_long,
            );
            out = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
                as *mut zval;
            let mut __arr_1: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_1: *mut zval = out;
            (*__z_1).value.arr = __arr_1 as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            j = 0 as size_t;
            while j < (*(*branch_info).branches.offset(i as isize)).outs_count as size_t
            {
                if (*(*branch_info).branches.offset(i as isize)).outs[j as usize] != 0 {
                    add_index_long(
                        out,
                        j as zend_ulong,
                        (*(*branch_info).branches.offset(i as isize)).outs[j as usize]
                            as zend_long,
                    );
                }
                j = j.wrapping_add(1);
            }
            add_assoc_zval(
                branch,
                b"out\0" as *const u8 as *const ::core::ffi::c_char,
                out,
            );
            out_hit = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
                as *mut zval;
            let mut __arr_2: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = out_hit;
            (*__z_2).value.arr = __arr_2 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            j = 0 as size_t;
            while j < (*(*branch_info).branches.offset(i as isize)).outs_count as size_t
            {
                if (*(*branch_info).branches.offset(i as isize)).outs[j as usize] != 0 {
                    add_index_long(
                        out_hit,
                        j as zend_ulong,
                        (*(*branch_info).branches.offset(i as isize))
                            .outs_hit[j as usize] as zend_long,
                    );
                }
                j = j.wrapping_add(1);
            }
            add_assoc_zval(
                branch,
                b"out_hit\0" as *const u8 as *const ::core::ffi::c_char,
                out_hit,
            );
            add_index_zval(branches, i as zend_ulong, branch);
            _efree(out_hit as *mut ::core::ffi::c_void);
            _efree(out as *mut ::core::ffi::c_void);
            _efree(branch as *mut ::core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }
    add_assoc_zval_ex(
        retval,
        b"branches\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        branches,
    );
    _efree(branches as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_paths(
    mut retval: *mut zval,
    mut branch_info: *mut xdebug_branch_info,
) {
    let mut paths: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut path: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut path_container: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    paths = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t) as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = paths;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while i < (*branch_info).path_info.paths_count {
        path = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
            as *mut zval;
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = path;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        path_container = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
            as *mut zval;
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = path_container;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        j = 0 as ::core::ffi::c_uint;
        while j < (**(*branch_info).path_info.paths.offset(i as isize)).elements_count {
            add_next_index_long(
                path,
                *(**(*branch_info).path_info.paths.offset(i as isize))
                    .elements
                    .offset(j as isize) as zend_long,
            );
            j = j.wrapping_add(1);
        }
        add_assoc_zval(
            path_container,
            b"path\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        add_assoc_long(
            path_container,
            b"hit\0" as *const u8 as *const ::core::ffi::c_char,
            (**(*branch_info).path_info.paths.offset(i as isize)).hit as zend_long,
        );
        add_next_index_zval(paths, path_container);
        _efree(path_container as *mut ::core::ffi::c_void);
        _efree(path as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    add_assoc_zval_ex(
        retval,
        b"paths\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        paths,
    );
    _efree(paths as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_cc_function(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
) {
    let mut function: *mut xdebug_coverage_function = (*e).ptr
        as *mut xdebug_coverage_function;
    let mut retval: *mut zval = ret as *mut zval;
    let mut function_info: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut trait_scope: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    function_info = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = function_info;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if !(*function).branch_info.is_null() {
        add_branches(function_info, (*function).branch_info);
        add_paths(function_info, (*function).branch_info);
    }
    trait_scope = xdebug_get_trait_scope((*function).name);
    if !trait_scope.is_null() {
        let mut with_scope: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s->%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*trait_scope).val as *mut ::core::ffi::c_char,
            (*function).name,
        );
        add_assoc_zval_ex(retval, with_scope, strlen(with_scope), function_info);
    } else {
        add_assoc_zval_ex(
            retval,
            (*function).name,
            strlen((*function).name),
            function_info,
        );
    }
    _efree(function_info as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_file(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
) {
    let mut file: *mut xdebug_coverage_file = (*e).ptr as *mut xdebug_coverage_file;
    let mut retval: *mut zval = ret as *mut zval;
    let mut lines: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut functions: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut file_info: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut target_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    lines = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t) as *mut zval;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = lines;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    xdebug_hash_apply(
        (*file).lines,
        lines as *mut ::core::ffi::c_void,
        Some(
            add_line
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                ) -> (),
        ),
    );
    target_hash = (if zval_get_type(lines) as ::core::ffi::c_int == IS_ARRAY {
        (*lines).value.arr as *mut _zend_array
    } else if zval_get_type(lines) as ::core::ffi::c_int == IS_OBJECT {
        (*(*(*lines).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*lines).value.obj as *mut zend_object)
            as *mut _zend_array
    } else {
        ::core::ptr::null_mut::<_zend_array>()
    }) as *mut HashTable;
    zend_hash_sort(
        target_hash,
        Some(
            xdebug_lineno_cmp
                as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
        ),
        0 as ::core::ffi::c_int != 0,
    );
    if xdebug_globals.globals.coverage.code_coverage_branch_check {
        file_info = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
            as *mut zval;
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = file_info;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        functions = _ecalloc(1 as size_t, ::core::mem::size_of::<zval>() as size_t)
            as *mut zval;
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = functions;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        xdebug_hash_apply(
            (*file).functions,
            functions as *mut ::core::ffi::c_void,
            Some(
                add_cc_function
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut xdebug_hash_element,
                    ) -> (),
            ),
        );
        add_assoc_zval_ex(
            file_info,
            b"lines\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            lines,
        );
        add_assoc_zval_ex(
            file_info,
            b"functions\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            functions,
        );
        add_assoc_zval_ex(
            retval,
            &raw mut (*(*file).name).val as *mut ::core::ffi::c_char,
            (*(*file).name).len,
            file_info,
        );
        _efree(functions as *mut ::core::ffi::c_void);
        _efree(file_info as *mut ::core::ffi::c_void);
    } else {
        add_assoc_zval_ex(
            retval,
            &raw mut (*(*file).name).val as *mut ::core::ffi::c_char,
            (*(*file).name).len,
            lines,
        );
    }
    _efree(lines as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_code_coverage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if xdebug_globals.globals.coverage.code_coverage_info.is_null() {
        return;
    }
    xdebug_hash_apply(
        xdebug_globals.globals.coverage.code_coverage_info,
        return_value as *mut ::core::ffi::c_void,
        Some(
            add_file
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                ) -> (),
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_function_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = xdebug_globals.globals.base.function_count as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_code_coverage_started(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    (*return_value).u1.type_info = (if xdebug_globals
        .globals
        .coverage
        .code_coverage_active as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_init_coverage_globals(
    mut xg: *mut xdebug_coverage_globals_t,
) {
    (*xg).previous_filename = ::core::ptr::null_mut::<zend_string>();
    (*xg).previous_file = ::core::ptr::null_mut::<xdebug_coverage_file>();
    (*xg).previous_mark_filename = ::core::ptr::null_mut::<zend_string>();
    (*xg).previous_mark_file = ::core::ptr::null_mut::<xdebug_coverage_file>();
    (*xg).paths_stack = ::core::ptr::null_mut::<xdebug_path_info>();
    (*xg).branches.size = 0 as ::core::ffi::c_uint;
    (*xg).branches.last_branch_nr = ::core::ptr::null_mut::<::core::ffi::c_int>();
    (*xg).code_coverage_active = 0 as ::core::ffi::c_int != 0;
    (*xg).dead_code_analysis_tracker_offset = zend_xdebug_cc_run_offset;
    (*xg).dead_code_last_start_id = 1 as ::core::ffi::c_long;
    (*xg).code_coverage_filter_offset = zend_xdebug_filter_offset as ::core::ffi::c_long;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_count_line_if_active(
    mut op_array: *mut zend_op_array,
    mut file: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int)
        && (*op_array)
            .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset
                as usize]
            .is_null()
    {
        xdebug_count_line(
            file,
            lineno,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_count_line_if_branch_check_active(
    mut op_array: *mut zend_op_array,
    mut file: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int)
        && xdebug_globals.globals.coverage.code_coverage_branch_check
            as ::core::ffi::c_int != 0
    {
        xdebug_coverage_count_line_if_active(op_array, file, lineno);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_record_if_active(
    mut execute_data: *mut zend_execute_data,
    mut op_array: *mut zend_op_array,
) {
    if (*op_array)
        .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset as usize]
        .is_null()
        && xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int
            != 0
    {
        xdebug_print_opcode_info(execute_data, (*execute_data).opline);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_compile_file(mut op_array: *mut zend_op_array) {
    if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int)
        && xdebug_globals.globals.coverage.code_coverage_unused as ::core::ffi::c_int
            != 0 && php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t)
    {
        xdebug_prefill_code_coverage(op_array);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_execute_ex(
    mut fse: *mut function_stack_entry,
    mut op_array: *mut zend_op_array,
    mut tmp_filename: *mut *mut zend_string,
    mut tmp_function_name: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut func_info: xdebug_func = _xdebug_func {
        object_class: ::core::ptr::null_mut::<zend_string>(),
        scope_class: ::core::ptr::null_mut::<zend_string>(),
        function: ::core::ptr::null_mut::<zend_string>(),
        include_filename: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        internal: 0,
    };
    if (*fse).filtered_code_coverage == 0
        && xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int
            != 0
        && xdebug_globals.globals.coverage.code_coverage_unused as ::core::ffi::c_int
            != 0
    {
        let mut buffer: [::core::ffi::c_char; 1024] = [0; 1024];
        *tmp_filename = zend_string_copy((*op_array).filename as *mut zend_string)
            as *mut zend_string;
        xdebug_build_fname_from_oparray(&raw mut func_info, op_array);
        xdebug_func_format(
            &raw mut buffer as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            &raw mut func_info,
        );
        *tmp_function_name = strdup(&raw mut buffer as *mut ::core::ffi::c_char);
        xdebug_code_coverage_start_of_function(op_array, *tmp_function_name);
        if !func_info.object_class.is_null() {
            zend_string_release(func_info.object_class as *mut zend_string);
        }
        if !func_info.scope_class.is_null() {
            zend_string_release(func_info.scope_class as *mut zend_string);
        }
        if !func_info.function.is_null() {
            zend_string_release(func_info.function as *mut zend_string);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_execute_ex_end(
    mut fse: *mut function_stack_entry,
    mut op_array: *mut zend_op_array,
    mut tmp_filename: *mut zend_string,
    mut tmp_function_name: *mut ::core::ffi::c_char,
) {
    if (*fse).filtered_code_coverage == 0
        && xdebug_globals.globals.coverage.code_coverage_active as ::core::ffi::c_int
            != 0
        && xdebug_globals.globals.coverage.code_coverage_unused as ::core::ffi::c_int
            != 0
    {
        xdebug_code_coverage_end_of_function(op_array, tmp_filename, tmp_function_name);
    }
    free(tmp_function_name as *mut ::core::ffi::c_void);
    zend_string_release(tmp_filename as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_init_oparray(mut op_array: *mut zend_op_array) {
    let mut tmp_fse: function_stack_entry = _function_stack_entry {
        function: _xdebug_func {
            object_class: ::core::ptr::null_mut::<zend_string>(),
            scope_class: ::core::ptr::null_mut::<zend_string>(),
            function: ::core::ptr::null_mut::<zend_string>(),
            include_filename: ::core::ptr::null_mut::<zend_string>(),
            type_0: 0,
            internal: 0,
        },
        function_nr: 0,
        user_defined_level: [0; 2],
        varc: 0,
        var: ::core::ptr::null_mut::<xdebug_var_name>(),
        return_value: ::core::ptr::null_mut::<zval>(),
        declared_vars: ::core::ptr::null_mut::<xdebug_llist>(),
        symbol_table: ::core::ptr::null_mut::<HashTable>(),
        execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
        is_variadic: 0,
        is_trampoline: 0,
        arg_done: 0,
        has_line_breakpoints: false,
        filtered_code_coverage: 0,
        filtered_stack: 0,
        filtered_tracing: 0,
        code_coverage_init: false,
        code_coverage_function_name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        code_coverage_filename: ::core::ptr::null_mut::<zend_string>(),
        lineno: 0,
        filename: ::core::ptr::null_mut::<zend_string>(),
        memory: 0,
        prev_memory: 0,
        nanotime: 0,
        function_call_traced: false,
        profile: xdebug_profile {
            nanotime: 0,
            nanotime_mark: 0,
            memory: 0,
            mem_mark: 0,
            call_list: ::core::ptr::null_mut::<xdebug_llist>(),
        },
        profiler: C2RustUnnamed_17 {
            lineno: 0,
            filename: ::core::ptr::null_mut::<zend_string>(),
            function: ::core::ptr::null_mut::<zend_string>(),
        },
        op_array: ::core::ptr::null_mut::<zend_op_array>(),
        soap_error_cb: None,
    };
    if xdebug_globals.globals.base.filter_type_code_coverage
        == XDEBUG_FILTER_NONE as zend_long
    {
        (*op_array)
            .reserved[xdebug_globals.globals.coverage.dead_code_analysis_tracker_offset
            as usize] = ::core::ptr::null_mut::<::core::ffi::c_void>();
        return;
    }
    tmp_fse.filename = (*op_array).filename;
    xdebug_build_fname_from_oparray(&raw mut tmp_fse.function, op_array);
    xdebug_filter_run_internal(
        &raw mut tmp_fse,
        XDEBUG_FILTER_CODE_COVERAGE,
        &raw mut tmp_fse.filtered_code_coverage,
        xdebug_globals.globals.base.filter_type_code_coverage as ::core::ffi::c_int,
        xdebug_globals.globals.base.filters_code_coverage,
    );
    xdebug_func_dtor_by_ref(&raw mut tmp_fse.function);
    (*op_array)
        .reserved[xdebug_globals.globals.coverage.code_coverage_filter_offset
        as usize] = tmp_fse.filtered_code_coverage as size_t as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn xdebug_switch_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut cur_opcode: *const zend_op = (*execute_data).opline;
    if !xdebug_globals.globals.coverage.code_coverage_active {
        return xdebug_call_original_opcode_handler_if_set(
            (*cur_opcode).opcode as ::core::ffi::c_int,
            execute_data,
        );
    }
    (*execute_data).opline = (*execute_data).opline.offset(1);
    return ZEND_USER_OPCODE_CONTINUE;
}
unsafe extern "C" fn xdebug_fiber_entry_ctor(
    mut path_info: *mut xdebug_path_info,
) -> *mut xdebug_fiber_entry {
    let mut tmp: *mut xdebug_fiber_entry = malloc(
        ::core::mem::size_of::<xdebug_fiber_entry>() as size_t,
    ) as *mut xdebug_fiber_entry;
    (*tmp).path_info = path_info;
    return tmp;
}
unsafe extern "C" fn xdebug_fiber_entry_dtor(mut entry: *mut xdebug_fiber_entry) {
    xdebug_path_info_dtor((*entry).path_info);
    free(entry as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn create_key_for_fiber(
    mut fiber: *mut zend_fiber_context,
) -> *mut zend_string {
    return zend_strpprintf(
        0 as size_t,
        b"{fiber-cc:%0lX}\0" as *const u8 as *const ::core::ffi::c_char,
        fiber as uintptr_t,
    );
}
unsafe extern "C" fn create_path_info_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) -> *mut xdebug_path_info {
    let mut tmp_path_info: *mut xdebug_path_info = xdebug_path_info_ctor();
    let mut entry: *mut xdebug_fiber_entry = xdebug_fiber_entry_ctor(tmp_path_info);
    xdebug_hash_add_or_update(
        xdebug_globals.globals.coverage.fiber_path_info_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        entry as *const ::core::ffi::c_void,
    );
    return tmp_path_info;
}
unsafe extern "C" fn remove_path_info_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) {
    xdebug_hash_extended_delete(
        xdebug_globals.globals.coverage.fiber_path_info_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
    );
}
unsafe extern "C" fn find_path_info_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) -> *mut xdebug_path_info {
    let mut entry: *mut xdebug_fiber_entry = ::core::ptr::null_mut::<
        xdebug_fiber_entry,
    >();
    xdebug_hash_extended_find(
        xdebug_globals.globals.coverage.fiber_path_info_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut entry as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    );
    return (*entry).path_info;
}
unsafe extern "C" fn xdebug_fiber_switch_coverage_observer(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    let mut current_path_info: *mut xdebug_path_info = ::core::ptr::null_mut::<
        xdebug_path_info,
    >();
    let mut to_key: *mut zend_string = create_key_for_fiber(to);
    if (*from).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut from_key: *mut zend_string = create_key_for_fiber(from);
        remove_path_info_for_fiber(from_key, from);
        zend_string_release(from_key as *mut zend_string);
    }
    if (*to).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        current_path_info = create_path_info_for_fiber(to_key, to);
    } else {
        current_path_info = find_path_info_for_fiber(to_key, to);
    }
    xdebug_globals.globals.coverage.paths_stack = current_path_info;
    zend_string_release(to_key as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_minit(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    zend_xdebug_cc_run_offset = zend_get_resource_handle(XDEBUG_NAME.as_ptr());
    zend_xdebug_filter_offset = zend_get_resource_handle(XDEBUG_NAME.as_ptr());
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_DIM,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_OBJ,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_STATIC_PROP,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_QM_ASSIGN,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_INCLUDE_OR_EVAL,
        Some(
            xdebug_coverage_include_or_eval_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_JMP,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_JMPZ,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_JMPZ_EX,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_JMPNZ,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_IDENTICAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_NOT_IDENTICAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_EQUAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_NOT_EQUAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_SMALLER,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_IS_SMALLER_OR_EQUAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_BOOL_NOT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ADD,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SUB,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_MUL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_DIV,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ADD_ARRAY_ELEMENT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_RETURN,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_RETURN_BY_REF,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_EXT_STMT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAR,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAR_NO_REF,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAR_NO_REF_EX,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_REF,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAL_EX,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SEND_VAR_EX,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_NEW,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_EXT_FCALL_BEGIN,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INIT_METHOD_CALL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INIT_STATIC_METHOD_CALL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INIT_FCALL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INIT_NS_FCALL_BY_NAME,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_CATCH,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_BOOL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INIT_ARRAY,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_DIM_R,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_DIM_W,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_OBJ_R,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_OBJ_W,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_OBJ_FUNC_ARG,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_DIM_FUNC_ARG,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_STATIC_PROP_FUNC_ARG,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_DIM_UNSET,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_OBJ_UNSET,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_CLASS,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_CONSTANT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FETCH_CLASS_CONSTANT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_CONCAT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FAST_CONCAT,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ISSET_ISEMPTY_DIM_OBJ,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ISSET_ISEMPTY_PROP_OBJ,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_CASE,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_DECLARE_LAMBDA_FUNCTION,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_INSTANCEOF,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FAST_RET,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ROPE_ADD,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ROPE_END,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_COALESCE,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_TYPE_CHECK,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_GENERATOR_CREATE,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_BIND_STATIC,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_BIND_LEXICAL,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_DECLARE_CLASS,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_DECLARE_CLASS_DELAYED,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SWITCH_STRING,
        Some(
            xdebug_switch_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_SWITCH_LONG,
        Some(
            xdebug_switch_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FRAMELESS_ICALL_0,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FRAMELESS_ICALL_1,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FRAMELESS_ICALL_2,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_FRAMELESS_ICALL_3,
        Some(
            xdebug_common_override_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        if !(i == ZEND_HANDLE_EXCEPTION) {
            if xdebug_isset_opcode_handler(i) == 0 {
                xdebug_set_opcode_handler(
                    i,
                    Some(
                        xdebug_check_branch_entry_handler
                            as unsafe extern "C" fn(
                                *mut zend_execute_data,
                            ) -> ::core::ffi::c_int,
                    ),
                );
            }
        }
        i += 1;
    }
    zend_observer_fiber_switch_register(
        Some(
            xdebug_fiber_switch_coverage_observer
                as unsafe extern "C" fn(
                    *mut zend_fiber_context,
                    *mut zend_fiber_context,
                ) -> (),
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_register_constants(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    zend_register_long_constant(
        b"XDEBUG_CC_UNUSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_CC_DEAD_CODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_CC_BRANCH_CHECK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_rinit() {
    xdebug_disable_opcache_optimizer();
    xdebug_globals.globals.coverage.code_coverage_active = 0 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.coverage.code_coverage_info = xdebug_hash_alloc(
        32 as ::core::ffi::c_int,
        Some(
            xdebug_coverage_file_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    xdebug_globals.globals.coverage.dead_code_analysis_tracker_offset = zend_xdebug_cc_run_offset;
    xdebug_globals.globals.coverage.dead_code_last_start_id = 1 as ::core::ffi::c_long;
    xdebug_globals.globals.coverage.code_coverage_filter_offset = zend_xdebug_filter_offset
        as ::core::ffi::c_long;
    xdebug_globals.globals.coverage.previous_filename = ::core::ptr::null_mut::<
        zend_string,
    >();
    xdebug_globals.globals.coverage.previous_file = ::core::ptr::null_mut::<
        xdebug_coverage_file,
    >();
    xdebug_globals.globals.coverage.prefill_function_count = 0 as size_t;
    xdebug_globals.globals.coverage.prefill_class_count = 0 as size_t;
    xdebug_globals.globals.coverage.visited_branches = xdebug_hash_alloc(
        2048 as ::core::ffi::c_int,
        None,
    );
    let mut fiber_key: *mut zend_string = create_key_for_fiber(
        executor_globals.main_fiber_context,
    );
    xdebug_globals.globals.coverage.fiber_path_info_stacks = xdebug_hash_alloc(
        64 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_fiber_entry) -> ()>,
            xdebug_hash_dtor_t,
        >(
            Some(
                xdebug_fiber_entry_dtor
                    as unsafe extern "C" fn(*mut xdebug_fiber_entry) -> (),
            ),
        ),
    );
    xdebug_globals.globals.coverage.paths_stack = create_path_info_for_fiber(
        fiber_key,
        executor_globals.main_fiber_context,
    );
    zend_string_release(fiber_key as *mut zend_string);
    xdebug_globals.globals.coverage.branches.size = 0 as ::core::ffi::c_uint;
    xdebug_globals.globals.coverage.branches.last_branch_nr = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_post_deactivate() {
    xdebug_globals.globals.coverage.code_coverage_active = 0 as ::core::ffi::c_int != 0;
    xdebug_hash_destroy(xdebug_globals.globals.coverage.code_coverage_info);
    xdebug_globals.globals.coverage.code_coverage_info = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    xdebug_hash_destroy(xdebug_globals.globals.coverage.visited_branches);
    xdebug_globals.globals.coverage.visited_branches = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    xdebug_hash_destroy(xdebug_globals.globals.coverage.fiber_path_info_stacks);
    xdebug_globals.globals.coverage.fiber_path_info_stacks = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    if !xdebug_globals.globals.coverage.branches.last_branch_nr.is_null() {
        free(
            xdebug_globals.globals.coverage.branches.last_branch_nr
                as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.coverage.branches.last_branch_nr = ::core::ptr::null_mut::<
            ::core::ffi::c_int,
        >();
        xdebug_globals.globals.coverage.branches.size = 0 as ::core::ffi::c_uint;
    }
    if !xdebug_globals.globals.coverage.previous_filename.is_null() {
        zend_string_release(
            xdebug_globals.globals.coverage.previous_filename as *mut zend_string,
        );
        xdebug_globals.globals.coverage.previous_filename = ::core::ptr::null_mut::<
            zend_string,
        >();
    }
    if !xdebug_globals.globals.coverage.previous_mark_filename.is_null() {
        zend_string_release(
            xdebug_globals.globals.coverage.previous_mark_filename as *mut zend_string,
        );
        xdebug_globals.globals.coverage.previous_mark_filename = ::core::ptr::null_mut::<
            zend_string,
        >();
    }
}
pub const XDEBUG_NAME: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Xdebug\0")
};
pub const XDEBUG_FILTER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_FILTER_CODE_COVERAGE: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
