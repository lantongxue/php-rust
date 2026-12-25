// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_entry {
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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}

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
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_vstrpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> *mut zend_string;
    fn zend_strpprintf_unchecked(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    static mut zend_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_get_compiled_lineno() -> ::core::ffi::c_int;
    fn zend_user_exception_handler();
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_register_internal_interface(
        orig_class_entry: *mut zend_class_entry,
    ) -> *mut zend_class_entry;
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_update_property_ex(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        value: *mut zval,
    );
    fn zend_unset_property(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
    );
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(object: *mut zend_object, class_type: *mut zend_class_entry);
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_get_object_type_case(
        ce: *const zend_class_entry,
        upper_case: bool,
    ) -> *const ::core::ffi::c_char;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_objects_new(ce: *mut zend_class_entry) -> *mut zend_object;
    fn zend_fetch_debug_backtrace(
        return_value: *mut zval,
        skip_last: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
        limit: ::core::ffi::c_int,
    );
    static mut zend_ce_stringable: *mut zend_class_entry;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_zval(
        dest: *mut smart_str,
        value: *const zval,
        truncate: size_t,
    ) -> zend_result;
    static mut zend_observer_errors_observed: bool;
    fn _zend_observer_error_notify(
        type_0: ::core::ffi::c_int,
        error_filename: *mut zend_string,
        error_lineno: uint32_t,
        message: *mut zend_string,
    );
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
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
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
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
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
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_function_entry = _zend_function_entry;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const DEBUG_BACKTRACE_IGNORE_ARGS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_0_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
) {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_get_object_type_uc(
    mut ce: *const zend_class_entry,
) -> *const ::core::ffi::c_char {
    return zend_get_object_type_case(ce, true_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || crate::zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_unwrap_reference(mut op: *mut zval) {
    if zval_refcount_p(op) == 1 as uint32_t {
        let mut _z: *mut zval = op;
        let mut ref_0: *mut zend_reference = ::core::ptr::null_mut::<zend_reference>();
        ref_0 = (*_z).value.ref_0;
        let mut _z1: *mut zval = _z;
        let mut _z2: *const zval = &raw mut (*ref_0).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if 0 != 0 {
            if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                _efree_8(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                _efree_16(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                _efree_24(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                _efree_32(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                _efree_40(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                _efree_48(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                _efree_56(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                _efree_64(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                _efree_80(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                _efree_96(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                _efree_112(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                _efree_128(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                _efree_160(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                _efree_192(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                _efree_224(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                _efree_256(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                _efree_320(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                _efree_384(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                _efree_448(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                _efree_512(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                _efree_640(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                _efree_768(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                _efree_896(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                _efree_1024(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                _efree_1280(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                _efree_1536(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                _efree_1792(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                _efree_2048(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                _efree_2560(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                _efree_3072(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            } else {
                _efree_huge(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            }
        } else {
            _efree(ref_0 as *mut ::core::ffi::c_void);
        }
    } else {
        zval_delref_p(op as *mut zval);
        let mut _z1_0: *mut zval = op;
        let mut _z2_0: *const zval = &raw mut (*(*op).value.ref_0).val;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const ZEND_EXCEPTION_MESSAGE_OFF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_EXCEPTION_CODE_OFF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_EXCEPTION_FILE_OFF: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_EXCEPTION_LINE_OFF: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_EXCEPTION_TRACE_OFF: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZEND_EXCEPTION_PREVIOUS_OFF: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[no_mangle]
pub static mut zend_ce_throwable: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_exception: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_error_exception: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_compile_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_parse_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_type_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_argument_count_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_value_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_arithmetic_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_division_by_zero_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_unhandled_match_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_request_parse_body_exception: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut zend_ce_unwind_exit: zend_class_entry = _zend_class_entry {
    type_0: 0,
    name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    c2rust_unnamed: C2RustUnnamed_13 {
        parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
    },
    refcount: 0,
    ce_flags: 0,
    default_properties_count: 0,
    default_static_members_count: 0,
    default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
    default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
    static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
    function_table: _zend_array {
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
    },
    properties_info: _zend_array {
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
    },
    constants_table: _zend_array {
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
    },
    mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
        as *mut zend_class_mutable_data,
    inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
        as *mut zend_inheritance_cache_entry,
    properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
        as *mut *mut _zend_property_info,
    constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
    iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
        as *mut zend_class_iterator_funcs,
    arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
        as *mut zend_class_arrayaccess_funcs,
    c2rust_unnamed_0: C2RustUnnamed_12 {
        create_object: None,
    },
    get_iterator: None,
    get_static_method: None,
    serialize: None,
    unserialize: None,
    num_interfaces: 0,
    num_traits: 0,
    num_hooked_props: 0,
    num_hooked_prop_variance_checks: 0,
    c2rust_unnamed_1: C2RustUnnamed_11 {
        interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
    },
    trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
    trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
    trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
        as *mut *mut zend_trait_precedence,
    attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
    enum_backing_type: 0,
    backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
    doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
    info: C2RustUnnamed_8 {
        user: C2RustUnnamed_10 {
            filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
            line_start: 0,
            line_end: 0,
        },
    },
};
static mut zend_ce_graceful_exit: zend_class_entry = _zend_class_entry {
    type_0: 0,
    name: ::core::ptr::null::<zend_string>() as *mut zend_string,
    c2rust_unnamed: C2RustUnnamed_13 {
        parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
    },
    refcount: 0,
    ce_flags: 0,
    default_properties_count: 0,
    default_static_members_count: 0,
    default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
    default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
    static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
    function_table: _zend_array {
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
    },
    properties_info: _zend_array {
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
    },
    constants_table: _zend_array {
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
    },
    mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
        as *mut zend_class_mutable_data,
    inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
        as *mut zend_inheritance_cache_entry,
    properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
        as *mut *mut _zend_property_info,
    constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
    clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
    default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
    iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
        as *mut zend_class_iterator_funcs,
    arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
        as *mut zend_class_arrayaccess_funcs,
    c2rust_unnamed_0: C2RustUnnamed_12 {
        create_object: None,
    },
    get_iterator: None,
    get_static_method: None,
    serialize: None,
    unserialize: None,
    num_interfaces: 0,
    num_traits: 0,
    num_hooked_props: 0,
    num_hooked_prop_variance_checks: 0,
    c2rust_unnamed_1: C2RustUnnamed_11 {
        interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
    },
    trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
    trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
    trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
        as *mut *mut zend_trait_precedence,
    attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
    enum_backing_type: 0,
    backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
    doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
    info: C2RustUnnamed_8 {
        user: C2RustUnnamed_10 {
            filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
            line_start: 0,
            line_end: 0,
        },
    },
};
#[no_mangle]
pub static mut zend_throw_exception_hook: Option<unsafe extern "C" fn(*mut zend_object) -> ()> =
    None;
static mut default_exception_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
unsafe extern "C" fn zend_implement_throwable(
    mut interface: *mut zend_class_entry,
    mut class_type: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut root: *const zend_class_entry = class_type;
    while crate::zend_type_core::ptr_is_present((*root).c2rust_unnamed.parent.is_null()) {
        root = (*root).c2rust_unnamed.parent;
    }
    if zend_string_equals_cstr(
        (*root).name,
        b"Exception\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            (*root).name,
            b"Error\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        return SUCCESS as ::core::ffi::c_int;
    }
    let mut can_extend: bool = crate::zend_type_core::flags_are_clear((*class_type).ce_flags, ZEND_ACC_ENUM as uint32_t);
    zend_error_noreturn(
        E_ERROR,
        if crate::zend_type_core::value_is_nonzero(can_extend as ::core::ffi::c_int) {
            b"%s %s cannot implement interface %s, extend Exception or Error instead\0" as *const u8
                as *const ::core::ffi::c_char
        } else {
            b"%s %s cannot implement interface %s\0" as *const u8 as *const ::core::ffi::c_char
        },
        zend_get_object_type_uc(class_type),
        &raw mut (*(*class_type).name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*interface).name).val as *mut ::core::ffi::c_char,
    );
}
#[inline]
unsafe extern "C" fn i_get_exception_base(mut object: *const zend_object) -> *mut zend_class_entry {
    return if crate::zend_type_core::value_is_nonzero(instanceof_function((*object).ce, zend_ce_exception) as ::core::ffi::c_int) {
        zend_ce_exception
    } else {
        zend_ce_error
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_exception_base(
    mut object: *const zend_object,
) -> *mut zend_class_entry {
    return i_get_exception_base(object);
}
#[no_mangle]
pub unsafe extern "C" fn zend_exception_set_previous(
    mut exception: *mut zend_object,
    mut add_previous: *mut zend_object,
) {
    let mut previous: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ancestor: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ex: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut base_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::exception_set_previous_missing(
        crate::zend_type_core::ptr_is_absent(exception.is_null()),
        crate::zend_type_core::ptr_is_absent(add_previous.is_null()),
    ) {
        return;
    }
    if crate::zend_type_core::exception_set_previous_rejected(
        exception == add_previous,
        zend_is_unwind_exit(exception),
        zend_is_graceful_exit(exception),
        zend_is_unwind_exit(add_previous),
        zend_is_graceful_exit(add_previous),
    ) {
        zend_object_release(add_previous);
        return;
    }
    let mut __z: *mut zval = &raw mut pv;
    (*__z).value.obj = add_previous as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let mut __z_0: *mut zval = &raw mut zv;
    (*__z_0).value.obj = exception as *mut zend_object;
    (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
    ex = &raw mut zv;
    loop {
        ancestor = zend_read_property_ex(
            i_get_exception_base(add_previous),
            add_previous,
            *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval;
        if crate::zend_type_core::exception_unwrap_reference(zval_get_type(ancestor) as ::core::ffi::c_int) {
            ancestor = &raw mut (*(*ancestor).value.ref_0).val as *mut zval;
        }
        while crate::zend_type_core::exception_ancestor_is_object(
            zval_get_type(ancestor) as ::core::ffi::c_int,
        ) {
            if crate::zend_type_core::exception_ancestor_cycle((*ancestor).value.obj == (*ex).value.obj) {
                zend_object_release(add_previous);
                return;
            }
            ancestor = zend_read_property_ex(
                i_get_exception_base((*ancestor).value.obj),
                (*ancestor).value.obj as *mut zend_object,
                *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                    as *mut zend_string,
                1 as ::core::ffi::c_int != 0,
                &raw mut rv,
            ) as *mut zval;
            if crate::zend_type_core::exception_unwrap_reference(zval_get_type(ancestor) as ::core::ffi::c_int) {
                ancestor = &raw mut (*(*ancestor).value.ref_0).val as *mut zval;
            }
        }
        base_ce = i_get_exception_base((*ex).value.obj);
        previous = zend_read_property_ex(
            base_ce,
            (*ex).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval;
        if crate::zend_type_core::exception_unwrap_reference(zval_get_type(previous) as ::core::ffi::c_int) {
            previous = &raw mut (*(*previous).value.ref_0).val as *mut zval;
        }
        if crate::zend_type_core::exception_previous_is_null(
            zval_get_type(previous) as ::core::ffi::c_int,
        ) {
            zend_update_property_ex(
                base_ce,
                (*ex).value.obj as *mut zend_object,
                *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                    as *mut zend_string,
                &raw mut pv,
            );
            zend_gc_delref(&raw mut (*add_previous).gc);
            return;
        }
        ex = previous;
        if !crate::zend_type_core::exception_chain_continue((*ex).value.obj == add_previous) {
            break;
        }
    }
    zend_object_release(add_previous);
}
#[no_mangle]
pub unsafe extern "C" fn zend_exception_save() {
    if crate::zend_type_core::exception_save_link(crate::zend_type_core::ptr_is_present(executor_globals.prev_exception.is_null())) {
        zend_exception_set_previous(executor_globals.exception, executor_globals.prev_exception);
    }
    if crate::zend_type_core::exception_save_stash(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
        executor_globals.prev_exception = executor_globals.exception;
    }
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_exception_restore() {
    if crate::zend_type_core::exception_restore_decision(
        crate::zend_type_core::ptr_is_present(executor_globals.prev_exception.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
    ) != crate::zend_type_core::ExceptionRestore::Nothing
    {
        if crate::zend_type_core::exception_restore_decision(
            crate::zend_type_core::ptr_is_present(executor_globals.prev_exception.is_null()),
            crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        ) == crate::zend_type_core::ExceptionRestore::LinkPrevious
        {
            zend_exception_set_previous(
                executor_globals.exception,
                executor_globals.prev_exception,
            );
        } else {
            executor_globals.exception = executor_globals.prev_exception;
        }
        executor_globals.prev_exception = ::core::ptr::null_mut::<zend_object>();
    }
}
#[inline(always)]
unsafe extern "C" fn is_handle_exception_set() -> bool {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    if crate::zend_type_core::ptr_is_absent(execute_data.is_null()) || crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()) {
        return crate::zend_type_core::handle_exception_set(
            crate::zend_type_core::ptr_is_absent(execute_data.is_null()),
            crate::zend_type_core::ptr_is_present(execute_data.is_null()) && crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()),
            false,
            false,
        );
    }
    return crate::zend_type_core::handle_exception_set(
        false,
        false,
        !((*(*execute_data).func).common.type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION),
        (*(*execute_data).opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_exception_internal(mut exception: *mut zend_object) {
    if crate::zend_type_core::ptr_is_present(exception.is_null()) {
        let mut previous: *const zend_object = executor_globals.exception;
        if crate::zend_type_core::throw_internal_discard(
            crate::zend_type_core::ptr_is_present(previous.is_null()),
            crate::zend_type_core::ptr_is_present(previous.is_null()) && zend_is_unwind_exit(previous),
        ) {
            zend_object_release(exception);
            return;
        }
        zend_exception_set_previous(exception, executor_globals.exception);
        executor_globals.exception = exception;
        if crate::zend_type_core::throw_internal_return_after_link(crate::zend_type_core::ptr_is_present(previous.is_null())) {
            return;
        }
    }
    if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) {
        if crate::zend_type_core::throw_internal_silent_parse_error(
            crate::zend_type_core::ptr_is_present(exception.is_null()),
            crate::zend_type_core::ptr_is_present(exception.is_null()) && (*exception).ce == zend_ce_parse_error,
            crate::zend_type_core::ptr_is_present(exception.is_null()) && (*exception).ce == zend_ce_compile_error,
        ) {
            return;
        }
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            if crate::zend_type_core::throw_internal_user_handler(
                zval_get_type(&raw mut executor_globals.user_exception_handler) as ::core::ffi::c_int
                    != IS_UNDEF,
                zend_is_unwind_exit(executor_globals.exception),
                zend_is_graceful_exit(executor_globals.exception),
            ) {
                zend_user_exception_handler();
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    zend_exception_error(executor_globals.exception, E_ERROR);
                }
                return;
            } else {
                zend_exception_error(executor_globals.exception, E_ERROR);
            }
            _zend_bailout(
                b"/home/hatch/workspace/php-src/Zend/zend_exceptions.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                227 as uint32_t,
            );
        }
        zend_error_noreturn(
            E_CORE_ERROR,
            crate::zend_type_core::throw_no_stack_frame_literal().as_ptr() as *const ::core::ffi::c_char,
        );
    }
    if zend_throw_exception_hook.is_some() {
        zend_throw_exception_hook.expect("non-null function pointer")(exception);
    }
    if is_handle_exception_set() {
        return;
    }
    executor_globals.opline_before_exception = (*executor_globals.current_execute_data).opline;
    (*executor_globals.current_execute_data).opline =
        &raw mut executor_globals.exception_op as *mut zend_op;
}
#[no_mangle]
pub unsafe extern "C" fn zend_clear_exception() {
    let mut exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if crate::zend_type_core::exception_clear_release_prev(crate::zend_type_core::ptr_is_present(executor_globals.prev_exception.is_null())) {
        zend_object_release(executor_globals.prev_exception);
        executor_globals.prev_exception = ::core::ptr::null_mut::<zend_object>();
    }
    if crate::zend_type_core::exception_clear_nothing(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
        return;
    }
    exception = executor_globals.exception;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    zend_object_release(exception);
    if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
        (*executor_globals.current_execute_data).opline = executor_globals.opline_before_exception;
    }
}
unsafe extern "C" fn zend_update_property_num_checked(
    mut scope: *mut zend_class_entry,
    mut object: *mut zend_object,
    mut prop_num: uint32_t,
    mut member: *mut zend_string,
    mut value: *mut zval,
) {
    if crate::zend_type_core::exception_hooked_props((*(*object).ce).num_hooked_props) {
        zend_update_property_ex(
            if !crate::zend_type_core::exception_scope_fallback(crate::zend_type_core::ptr_is_absent(scope.is_null())) {
                scope
            } else {
                (*object).ce as *mut zend_class_entry
            },
            object,
            member,
            value as *mut zval,
        );
        zval_ptr_dtor(value as *mut zval);
        return;
    }
    let mut zv: *mut zval =
        (&raw mut (*object).properties_table as *mut zval).offset(prop_num as isize) as *mut zval;
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut _z1: *mut zval = zv;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
unsafe extern "C" fn zend_default_exception_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trace: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut object: *mut zend_object = zend_objects_new(class_type);
    object_properties_init(object, class_type);
    if crate::zend_type_core::exception_fetch_trace(crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())) {
        zend_fetch_debug_backtrace(
            &raw mut trace,
            0 as ::core::ffi::c_int,
            crate::zend_type_core::exception_trace_options(
                crate::zend_type_core::value_is_nonzero(executor_globals.exception_ignore_args as ::core::ffi::c_int),
                DEBUG_BACKTRACE_IGNORE_ARGS,
            ),
            0 as ::core::ffi::c_int,
        );
    } else {
        let mut __z: *mut zval = &raw mut trace;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    }
    zend_update_property_num_checked(
        i_get_exception_base(object),
        object,
        ZEND_EXCEPTION_TRACE_OFF as uint32_t,
        *zend_known_strings.offset(ZEND_STR_TRACE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut trace,
    );
    let mut use_executed = crate::zend_type_core::exception_use_executed_location(false, false);
    if class_type == zend_ce_parse_error || class_type == zend_ce_compile_error {
        filename = zend_get_compiled_filename();
        use_executed = crate::zend_type_core::exception_use_executed_location(
            true,
            crate::zend_type_core::ptr_is_absent(filename.is_null()),
        );
    }
    if use_executed {
        let mut _s: *const ::core::ffi::c_char = zend_get_executed_filename();
        let mut __z_0: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            object,
            ZEND_EXCEPTION_FILE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        let mut __z_1: *mut zval = &raw mut tmp;
        (*__z_1).value.lval = zend_get_executed_lineno() as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            object,
            ZEND_EXCEPTION_LINE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
    } else {
        let mut __z_2: *mut zval = &raw mut tmp;
        let mut __s_0: *mut zend_string = filename;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            object,
            ZEND_EXCEPTION_FILE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        let mut __z_3: *mut zval = &raw mut tmp;
        (*__z_3).value.lval = zend_get_compiled_lineno() as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            object,
            ZEND_EXCEPTION_LINE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
    }
    return object;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception___clone(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_exception(
        ::core::ptr::null_mut::<zend_class_entry>(),
        crate::zend_type_core::exception_clone_literal().as_ptr() as *const ::core::ffi::c_char,
        0 as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_exception_properties(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut message: *mut zend_string,
    mut code: zend_long,
    mut previous: *mut zval,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut object: *mut zval = &raw mut (*execute_data).This;
    if crate::zend_type_core::exception_update_message(crate::zend_type_core::ptr_is_present(message.is_null())) {
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = message;
        (*__z).value.str_0 = __s as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_MESSAGE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        if crate::zend_type_core::exception_pending_return(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
            return FAILURE;
        }
    }
    if crate::zend_type_core::exception_update_code(code) {
        let mut __z_0: *mut zval = &raw mut tmp;
        (*__z_0).value.lval = code;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_CODE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        if crate::zend_type_core::exception_pending_return(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
            return FAILURE;
        }
    }
    if crate::zend_type_core::exception_update_previous(crate::zend_type_core::ptr_is_present(previous.is_null())) {
        zval_addref_p(previous as *mut zval);
        zend_update_property_num_checked(
            zend_ce_exception,
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_PREVIOUS_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                as *mut zend_string,
            previous,
        );
        if crate::zend_type_core::exception_pending_return(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut code: zend_long = 0 as zend_long;
    let mut previous: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::exception_construct_failed(zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        crate::zend_type_core::exception_construct_spec().as_ptr() as *const ::core::ffi::c_char,
        &raw mut message,
        &raw mut code,
        &raw mut previous,
        zend_ce_throwable,
    ) as ::core::ffi::c_int) {
        return;
    }
    if crate::zend_type_core::exception_construct_failed(
        zend_update_exception_properties(execute_data, return_value, message, code, previous)
            as ::core::ffi::c_int,
    ) {
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception___wakeup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pvalue: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut object: *mut zval = &raw mut (*execute_data).This;
    pvalue = zend_read_property_ex(
        i_get_exception_base((*object).value.obj),
        (*object).value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
        &raw mut value,
    ) as *mut zval;
    if (zval_get_type(pvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        pvalue = &raw mut (*(*pvalue).value.ref_0).val as *mut zval;
    }
    if crate::zend_type_core::exception_wakeup_unset_message(
        zval_get_type(pvalue) as ::core::ffi::c_int,
    ) {
        zend_unset_property(
            i_get_exception_base((*object).value.obj),
            (*object).value.obj as *mut zend_object,
            &raw mut (**zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)).len,
        );
    }
    pvalue = zend_read_property_ex(
        i_get_exception_base((*object).value.obj),
        (*object).value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
        &raw mut value,
    ) as *mut zval;
    if (zval_get_type(pvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        pvalue = &raw mut (*(*pvalue).value.ref_0).val as *mut zval;
    }
    if crate::zend_type_core::exception_wakeup_unset_code(
        zval_get_type(pvalue) as ::core::ffi::c_int,
    ) {
        zend_unset_property(
            i_get_exception_base((*object).value.obj),
            (*object).value.obj as *mut zend_object,
            &raw mut (**zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)).val
                as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)).len,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ErrorException___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut code: zend_long = 0 as zend_long;
    let mut severity: zend_long = E_ERROR as zend_long;
    let mut lineno: zend_long = 0;
    let mut lineno_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut previous: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::exception_construct_failed(zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        crate::zend_type_core::error_exception_construct_spec().as_ptr() as *const ::core::ffi::c_char,
        &raw mut message,
        &raw mut code,
        &raw mut severity,
        &raw mut filename,
        &raw mut lineno,
        &raw mut lineno_is_null,
        &raw mut previous,
        zend_ce_throwable,
    ) as ::core::ffi::c_int) {
        return;
    }
    object = &raw mut (*execute_data).This as *mut zval;
    if crate::zend_type_core::exception_construct_failed(
        zend_update_exception_properties(execute_data, return_value, message, code, previous)
            as ::core::ffi::c_int,
    ) {
        return;
    }
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = severity;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_update_property_ex(
        zend_ce_exception,
        (*object).value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_SEVERITY as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut tmp,
    );
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if crate::zend_type_core::error_exception_update_filename(crate::zend_type_core::ptr_is_present(filename.is_null())) {
        let mut __z_0: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = filename;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_FILE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
    }
    if crate::zend_type_core::error_exception_update_lineno(lineno_is_null) {
        let mut __z_1: *mut zval = &raw mut tmp;
        (*__z_1).value.lval = lineno;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_LINE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
    } else if crate::zend_type_core::error_exception_zero_lineno(lineno_is_null, crate::zend_type_core::ptr_is_present(filename.is_null())) {
        let mut __z_2: *mut zval = &raw mut tmp;
        (*__z_2).value.lval = 0 as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_num_checked(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*object).value.obj as *mut zend_object,
            ZEND_EXCEPTION_LINE_OFF as uint32_t,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zval_get_string(prop as *mut zval);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getLine(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zval_get_long(prop);
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getMessage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zval_get_string(prop as *mut zval);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getCode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    if crate::zend_type_core::exception_unwrap_reference(zval_get_type(prop) as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        prop = &raw mut (*(*prop).value.ref_0).val as *mut zval;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = prop;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::exception_copy_addref(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getTrace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_TRACE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    if crate::zend_type_core::exception_unwrap_reference(zval_get_type(prop) as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        prop = &raw mut (*(*prop).value.ref_0).val as *mut zval;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = prop;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::exception_copy_addref(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ErrorException_getSeverity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    prop = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_SEVERITY as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    if crate::zend_type_core::exception_unwrap_reference(zval_get_type(prop) as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        prop = &raw mut (*(*prop).value.ref_0).val as *mut zval;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = prop;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::exception_copy_addref(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
unsafe extern "C" fn _build_trace_args(mut arg: *mut zval, mut str: *mut smart_str) {
    if (zval_get_type(arg) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        arg = &raw mut (*(*arg).value.ref_0).val as *mut zval;
    }
    if smart_str_append_zval(
        str,
        arg,
        executor_globals.exception_string_param_max_len as size_t,
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        smart_str_appends(str, crate::zend_type_core::trace_arg_separator_literal().as_ptr() as *const ::core::ffi::c_char);
    } else {
        match crate::zend_type_core::trace_arg_kind(zval_get_type(arg) as ::core::ffi::c_int) {
            crate::zend_type_core::TraceArgKind::Resource => {
                smart_str_appends(
                    str,
                    crate::zend_type_core::trace_resource_literal().as_ptr() as *const ::core::ffi::c_char,
                );
                smart_str_append_long(str, (*(*arg).value.res).handle);
                smart_str_appends(str, crate::zend_type_core::trace_arg_separator_literal().as_ptr() as *const ::core::ffi::c_char);
            }
            crate::zend_type_core::TraceArgKind::Array => {
                smart_str_appends(str, crate::zend_type_core::trace_array_literal().as_ptr() as *const ::core::ffi::c_char);
            }
            crate::zend_type_core::TraceArgKind::Object => {
                let mut class_name: *mut zend_string =
                    (*(*(*arg).value.obj).handlers)
                        .get_class_name
                        .expect("non-null function pointer")((*arg).value.obj);
                smart_str_appends(str, crate::zend_type_core::trace_object_open_literal().as_ptr() as *const ::core::ffi::c_char);
                smart_str_appends(str, &raw mut (*class_name).val as *mut ::core::ffi::c_char);
                smart_str_appends(str, crate::zend_type_core::trace_object_close_literal().as_ptr() as *const ::core::ffi::c_char);
                zend_string_release_ex(
                    class_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            crate::zend_type_core::TraceArgKind::Other => {}
        }
    };
}
unsafe extern "C" fn _build_trace_string(
    mut str: *mut smart_str,
    mut ht: *const HashTable,
    mut num: uint32_t,
) {
    let mut file: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    smart_str_appendc(str, '#' as i32 as ::core::ffi::c_char);
    smart_str_append_long(str, num as zend_long);
    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
    file = zend_hash_find_known_hash(
        ht,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(file.is_null()) {
        if !crate::zend_type_core::trace_field_is_string(
            zval_get_type(file) as ::core::ffi::c_int,
        ) {
            zend_error(
                E_WARNING,
                crate::zend_type_core::trace_file_not_string_literal().as_ptr() as *const ::core::ffi::c_char,
            );
            smart_str_appends(
                str,
                crate::zend_type_core::trace_unknown_file_literal().as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            let mut line: zend_long = 0 as zend_long;
            tmp = zend_hash_find_known_hash(
                ht,
                *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize),
            ) as *mut zval;
            if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
                if crate::zend_type_core::trace_line_is_int(
                    zval_get_type(tmp) as ::core::ffi::c_int,
                ) {
                    line = (*tmp).value.lval;
                } else {
                    zend_error(
                        E_WARNING,
                        crate::zend_type_core::trace_line_not_int_literal().as_ptr() as *const ::core::ffi::c_char,
                    );
                }
            }
            smart_str_append(str, (*file).value.str_0);
            smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            smart_str_append_long(str, line);
            smart_str_appends(str, b"): \0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else {
        smart_str_appends(
            str,
            crate::zend_type_core::trace_internal_function_literal().as_ptr() as *const ::core::ffi::c_char,
        );
    }
    tmp = zend_hash_find(
        ht,
        *zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
        if !crate::zend_type_core::trace_field_is_string(
            zval_get_type(tmp) as ::core::ffi::c_int,
        ) {
            zend_error(
                E_WARNING,
                crate::zend_type_core::trace_value_not_string_format().as_ptr() as *const ::core::ffi::c_char,
                &raw mut (**zend_known_strings
                    .offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            );
            smart_str_appends(
                str,
                crate::zend_type_core::trace_unknown_literal().as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            smart_str_appends(
                str,
                &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
            );
        }
    }
    tmp = zend_hash_find(
        ht,
        *zend_known_strings.offset(ZEND_STR_TYPE as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
        if !crate::zend_type_core::trace_field_is_string(
            zval_get_type(tmp) as ::core::ffi::c_int,
        ) {
            zend_error(
                E_WARNING,
                crate::zend_type_core::trace_value_not_string_format().as_ptr() as *const ::core::ffi::c_char,
                &raw mut (**zend_known_strings.offset(ZEND_STR_TYPE as ::core::ffi::c_int as isize))
                    .val as *mut ::core::ffi::c_char,
            );
            smart_str_appends(
                str,
                crate::zend_type_core::trace_unknown_literal().as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            smart_str_appends(
                str,
                &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
            );
        }
    }
    tmp = zend_hash_find(
        ht,
        *zend_known_strings.offset(ZEND_STR_FUNCTION as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
        if !crate::zend_type_core::trace_field_is_string(
            zval_get_type(tmp) as ::core::ffi::c_int,
        ) {
            zend_error(
                E_WARNING,
                crate::zend_type_core::trace_value_not_string_format().as_ptr() as *const ::core::ffi::c_char,
                &raw mut (**zend_known_strings
                    .offset(ZEND_STR_FUNCTION as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            );
            smart_str_appends(
                str,
                crate::zend_type_core::trace_unknown_literal().as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            smart_str_appends(
                str,
                &raw mut (*(*tmp).value.str_0).val as *mut ::core::ffi::c_char,
            );
        }
    }
    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
    tmp = zend_hash_find_known_hash(
        ht,
        *zend_known_strings.offset(ZEND_STR_ARGS as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
        if crate::zend_type_core::trace_args_is_array(
            zval_get_type(tmp) as ::core::ffi::c_int,
        ) {
            let mut last_len: size_t = (*(*str).s).len;
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = (*tmp).value.arr;
            let mut __h: zend_ulong = 0;
            let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut _idx: uint32_t = 0 as uint32_t;
            let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
            );
            let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
                .offset((_idx as size_t).wrapping_mul(_size) as isize)
                as *mut zval;
            let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
            while crate::zend_type_core::value_is_positive(_count) {
                let mut _z: *mut zval = __z;
                if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    __z = __z.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z as *mut Bucket;
                    __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                    __h = (*_p).h;
                    __key = (*_p).key as *mut zend_string;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z = (*_z).value.zv as *mut zval;
                    }
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    name = __key;
                    arg = _z;
                    if crate::zend_type_core::ptr_is_present(name.is_null()) {
                        smart_str_append(str, name);
                        smart_str_appends(str, b": \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    _build_trace_args(arg, str);
                }
                _count = _count.wrapping_sub(1);
            }
            if last_len != (*(*str).s).len {
                (*(*str).s).len = (*(*str).s).len.wrapping_sub(2 as size_t);
            }
        } else {
            zend_error(
                E_WARNING,
                crate::zend_type_core::trace_args_not_array_literal().as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
    smart_str_appends(str, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn zend_trace_to_string(
    mut trace: *const HashTable,
    mut include_main: bool,
) -> *mut zend_string {
    let mut index: zend_ulong = 0;
    let mut frame: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num: uint32_t = 0 as uint32_t;
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut __ht: *const HashTable = trace;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            index = __h;
            frame = _z;
            if !crate::zend_type_core::trace_frame_is_array(
                zval_get_type(frame) as ::core::ffi::c_int,
            ) {
                zend_error(
                    E_WARNING,
                    crate::zend_type_core::trace_frame_not_array_format().as_ptr() as *const ::core::ffi::c_char,
                    index,
                );
            } else {
                let fresh0 = num;
                num = num.wrapping_add(1);
                _build_trace_string(&raw mut str, (*frame).value.arr, fresh0);
            }
        }
        _count = _count.wrapping_sub(1);
    }
    if include_main {
        smart_str_appendc(&raw mut str, '#' as i32 as ::core::ffi::c_char);
        smart_str_append_long(&raw mut str, num as zend_long);
        smart_str_appends(
            &raw mut str,
            crate::zend_type_core::trace_main_literal().as_ptr() as *const ::core::ffi::c_char,
        );
    }
    smart_str_0(&raw mut str);
    return if crate::zend_type_core::ptr_is_present(str.s.is_null()) {
        str.s
    } else {
        zend_empty_string as *mut zend_string
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getTraceAsString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut object: *mut zval = &raw mut (*execute_data).This;
    let mut base_ce: *mut zend_class_entry = i_get_exception_base((*object).value.obj);
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trace: *const zval = zend_read_property_ex(
        base_ce,
        (*object).value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_TRACE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
        &raw mut rv,
    );
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if crate::zend_type_core::exception_unwrap_reference(zval_get_type(trace) as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        trace = &raw mut (*(*trace).value.ref_0).val;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_trace_to_string((*trace).value.arr, 1 as ::core::ffi::c_int != 0);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception_getPrevious(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut _z3: *mut zval = zend_read_property_ex(
        i_get_exception_base((*execute_data).This.value.obj),
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
        &raw mut rv,
    ) as *mut zval;
    if crate::zend_type_core::exception_previous_addref(
        (*_z3).u1.type_info,
        Z_TYPE_FLAGS_MASK as uint32_t,
    ) != crate::zend_type_core::PreviousAddref::None
    {
        if crate::zend_type_core::exception_previous_addref(
            (*_z3).u1.type_info,
            Z_TYPE_FLAGS_MASK as uint32_t,
        ) == crate::zend_type_core::PreviousAddref::Unwrap
        {
            _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
            if crate::zend_type_core::exception_copy_addref(
                (*_z3).u1.type_info,
                Z_TYPE_FLAGS_MASK as uint32_t,
            ) {
                zval_addref_p(_z3 as *mut zval);
            }
        } else {
            zval_addref_p(_z3 as *mut zval);
        }
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = _z3;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Exception___toString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut trace: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut exception: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::exception_none_args_rejected((*execute_data).This.u2.num_args) {
        zend_wrong_parameters_none_error();
        return;
    }
    str = zend_empty_string as *mut zend_string;
    exception = &raw mut (*execute_data).This as *mut zval;
    base_ce = i_get_exception_base((*exception).value.obj);
    let mut getTraceAsString: *mut zend_function = zend_hash_str_find_ptr(
        &raw mut (*base_ce).function_table,
        crate::zend_type_core::exception_gettraceasstring_name().as_ptr() as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    fci.function_name.u1.type_info = IS_UNDEF as uint32_t;
    fci.retval = &raw mut trace as *mut zval;
    fci.param_count = 0 as uint32_t;
    fci.params = ::core::ptr::null_mut::<zval>();
    fci.object = ::core::ptr::null_mut::<zend_object>();
    fci.named_params = ::core::ptr::null_mut::<HashTable>();
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    fcc.function_handler = getTraceAsString;
    fcc.called_scope = base_ce;
    fcc.closure = ::core::ptr::null_mut::<zend_object>();
    while crate::zend_type_core::ptr_is_present(exception.is_null())
        && zval_get_type(exception) as ::core::ffi::c_int == IS_OBJECT
        && instanceof_function((*(*exception).value.obj).ce, zend_ce_throwable)
            as ::core::ffi::c_int
            != 0
    {
        let mut prev_str: *mut zend_string = str;
        let mut message: *mut zend_string = zval_get_string(zend_read_property_ex(
            i_get_exception_base((*exception).value.obj),
            (*exception).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        let mut file: *mut zend_string = zval_get_string(zend_read_property_ex(
            i_get_exception_base((*exception).value.obj),
            (*exception).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        let mut line: zend_long = zval_get_long(zend_read_property_ex(
            i_get_exception_base((*exception).value.obj),
            (*exception).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ));
        fcc.object = (*exception).value.obj as *mut zend_object;
        fcc.calling_scope = (*(*exception).value.obj).ce as *mut zend_class_entry;
        zend_call_function(&raw mut fci, &raw mut fcc);
        if !crate::zend_type_core::exception_trace_is_string(
            zval_get_type(&raw mut trace) as ::core::ffi::c_int,
        ) {
            zval_ptr_dtor(&raw mut trace);
            trace.u1.type_info = IS_UNDEF as uint32_t;
        }
        if crate::zend_type_core::exception_called_in_applies(
            (*(*exception).value.obj).ce == zend_ce_type_error,
            (*(*exception).value.obj).ce == zend_ce_argument_count_error,
            !strstr(
                &raw mut (*message).val as *mut ::core::ffi::c_char,
                crate::zend_type_core::exception_called_in_needle().as_ptr()
                    as *const ::core::ffi::c_char,
            )
            .is_null(),
        ) {
            let mut real_message: *mut zend_string = zend_strpprintf_unchecked(
                0 as size_t,
                crate::zend_type_core::exception_and_defined_format().as_ptr() as *const ::core::ffi::c_char,
                message,
            );
            zend_string_release_ex(message as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            message = real_message;
        }
        let mut tmp_trace: *mut zend_string = if crate::zend_type_core::exception_trace_usable(
            zval_get_type(&raw mut trace) as ::core::ffi::c_int,
            if zval_get_type(&raw mut trace) as ::core::ffi::c_int == IS_STRING {
                (*trace.value.str_0).len
            } else {
                0
            },
        ) {
            zend_string_copy(trace.value.str_0 as *mut zend_string) as *mut zend_string
        } else {
            zend_string_init(
                crate::zend_type_core::exception_main_trace_literal().as_ptr() as *const ::core::ffi::c_char,
                strlen(crate::zend_type_core::exception_main_trace_literal().as_ptr() as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string
        };
        let mut name: *mut zend_string = (*(*(*exception).value.obj).ce).name;
        if crate::zend_type_core::value_is_positive((*message).len) {
            let mut message_zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z: *mut zval = &raw mut message_zv;
            let mut __s: *mut zend_string = message;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            str = zend_strpprintf_unchecked(
                0 as size_t,
                crate::zend_type_core::exception_tostring_format(true).as_ptr()
                    as *const ::core::ffi::c_char,
                name,
                message,
                file,
                line,
                tmp_trace,
                crate::zend_type_core::exception_next_separator((*prev_str).len).as_ptr()
                    as *const ::core::ffi::c_char,
                prev_str,
            );
        } else {
            str = zend_strpprintf_unchecked(
                0 as size_t,
                crate::zend_type_core::exception_tostring_format(false).as_ptr() as *const ::core::ffi::c_char,
                name,
                file,
                line,
                tmp_trace,
                crate::zend_type_core::exception_next_separator((*prev_str).len).as_ptr()
                    as *const ::core::ffi::c_char,
                prev_str,
            );
        }
        zend_string_release_ex(tmp_trace as *mut zend_string, false_0 != 0);
        zend_string_release_ex(prev_str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(message as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(file as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zval_ptr_dtor(&raw mut trace);
        (*(*exception).value.counted).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        exception = zend_read_property_ex(
            i_get_exception_base((*exception).value.obj),
            (*exception).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval;
        if (zval_get_type(exception) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            exception = &raw mut (*(*exception).value.ref_0).val as *mut zval;
        }
        if zval_get_type(exception) as ::core::ffi::c_int == IS_OBJECT
            && crate::zend_type_core::flags_any_set(zval_gc_flags((*(*exception).value.counted).gc.u.type_info), GC_PROTECTED as uint32_t)
        {
            break;
        }
    }
    exception = &raw mut (*execute_data).This as *mut zval;
    let mut previous_base_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    while zval_get_type(exception) as ::core::ffi::c_int == IS_OBJECT
        && {
            previous_base_ce = i_get_exception_base((*exception).value.obj);
            crate::zend_type_core::ptr_is_present(previous_base_ce.is_null())
        }
        && instanceof_function((*(*exception).value.obj).ce, previous_base_ce) as ::core::ffi::c_int
            != 0
    {
        if !(crate::zend_type_core::flags_any_set(zval_gc_flags((*(*exception).value.counted).gc.u.type_info), GC_PROTECTED as uint32_t))
        {
            break;
        }
        (*(*exception).value.counted).gc.u.type_info &=
            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        exception = zend_read_property_ex(
            i_get_exception_base((*exception).value.obj),
            (*exception).value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval;
        if (zval_get_type(exception) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            exception = &raw mut (*(*exception).value.ref_0).val as *mut zval;
        }
    }
    let mut __z_0: *mut zval = &raw mut tmp;
    let mut __s_0: *mut zend_string = str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_update_property_ex(
        base_ce,
        (*execute_data).This.value.obj as *mut zend_object,
        *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut tmp,
    );
    let mut __z_1: *mut zval = return_value;
    let mut __s_1: *mut zend_string = str;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
unsafe extern "C" fn zend_init_exception_class_entry(mut ce: *mut zend_class_entry) {
    (*ce).c2rust_unnamed_0.create_object = Some(
        zend_default_exception_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*ce).default_object_handlers = &raw mut default_exception_handlers;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_default_exception() {
    zend_ce_throwable = register_class_Throwable(zend_ce_stringable);
    (*zend_ce_throwable)
        .c2rust_unnamed_0
        .interface_gets_implemented = Some(
        zend_implement_throwable
            as unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zend_class_entry,
            ) -> ::core::ffi::c_int,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zend_class_entry,
            ) -> ::core::ffi::c_int,
        >;
    memcpy(
        &raw mut default_exception_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    default_exception_handlers.clone_obj = None;
    zend_ce_exception = register_class_Exception(zend_ce_throwable);
    zend_init_exception_class_entry(zend_ce_exception);
    zend_ce_error_exception = register_class_ErrorException(zend_ce_exception);
    zend_init_exception_class_entry(zend_ce_error_exception);
    zend_ce_error = register_class_Error(zend_ce_throwable);
    zend_init_exception_class_entry(zend_ce_error);
    zend_ce_compile_error = register_class_CompileError(zend_ce_error);
    zend_init_exception_class_entry(zend_ce_compile_error);
    zend_ce_parse_error = register_class_ParseError(zend_ce_compile_error);
    zend_init_exception_class_entry(zend_ce_parse_error);
    zend_ce_type_error = register_class_TypeError(zend_ce_error);
    zend_init_exception_class_entry(zend_ce_type_error);
    zend_ce_argument_count_error = register_class_ArgumentCountError(zend_ce_type_error);
    zend_init_exception_class_entry(zend_ce_argument_count_error);
    zend_ce_value_error = register_class_ValueError(zend_ce_error);
    zend_init_exception_class_entry(zend_ce_value_error);
    zend_ce_arithmetic_error = register_class_ArithmeticError(zend_ce_error);
    zend_init_exception_class_entry(zend_ce_arithmetic_error);
    zend_ce_division_by_zero_error = register_class_DivisionByZeroError(zend_ce_arithmetic_error);
    zend_init_exception_class_entry(zend_ce_division_by_zero_error);
    zend_ce_unhandled_match_error = register_class_UnhandledMatchError(zend_ce_error);
    zend_init_exception_class_entry(zend_ce_unhandled_match_error);
    zend_ce_request_parse_body_exception =
        register_class_RequestParseBodyException(zend_ce_exception);
    zend_init_exception_class_entry(zend_ce_request_parse_body_exception);
    memset(
        &raw mut zend_ce_unwind_exit as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    zend_ce_unwind_exit.name = zend_string_init_interned.expect("non-null function pointer")(
        crate::zend_type_core::unwind_exit_name().as_ptr() as *const ::core::ffi::c_char,
        strlen(crate::zend_type_core::unwind_exit_name().as_ptr() as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_ce_unwind_exit.default_object_handlers = &raw const std_object_handlers;
    zend_ce_unwind_exit.info.internal.builtin_functions =
        ::core::ptr::null::<_zend_function_entry>();
    memset(
        &raw mut zend_ce_graceful_exit as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    zend_ce_graceful_exit.name = zend_string_init_interned.expect("non-null function pointer")(
        crate::zend_type_core::graceful_exit_name().as_ptr() as *const ::core::ffi::c_char,
        strlen(crate::zend_type_core::graceful_exit_name().as_ptr() as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_ce_graceful_exit.default_object_handlers = &raw const std_object_handlers;
    zend_ce_graceful_exit.info.internal.builtin_functions =
        ::core::ptr::null::<_zend_function_entry>();
}
unsafe extern "C" fn zend_throw_exception_zstr(
    mut exception_ce: *mut zend_class_entry,
    mut message: *mut zend_string,
    mut code: zend_long,
) -> *mut zend_object {
    let mut ex: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::throw_default_ce(crate::zend_type_core::ptr_is_absent(exception_ce.is_null())) {
        exception_ce = zend_ce_exception;
    }
    object_init_ex(&raw mut ex, exception_ce);
    if crate::zend_type_core::throw_update_message(crate::zend_type_core::ptr_is_present(message.is_null())) {
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = message;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        zend_update_property_ex(
            exception_ce,
            ex.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
    }
    if crate::zend_type_core::throw_update_code(code) {
        let mut __z_0: *mut zval = &raw mut tmp;
        (*__z_0).value.lval = code;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_ex(
            exception_ce,
            ex.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
    }
    zend_throw_exception_internal(ex.value.obj as *mut zend_object);
    return ex.value.obj as *mut zend_object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_exception(
    mut exception_ce: *mut zend_class_entry,
    mut message: *const ::core::ffi::c_char,
    mut code: zend_long,
) -> *mut zend_object {
    let mut msg_str: *mut zend_string = if crate::zend_type_core::throw_make_message(crate::zend_type_core::ptr_is_present(message.is_null())) {
        zend_string_init(message, strlen(message), 0 as ::core::ffi::c_int != 0) as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    let mut ex: *mut zend_object = zend_throw_exception_zstr(exception_ce, msg_str, code);
    if crate::zend_type_core::throw_release_message(crate::zend_type_core::ptr_is_present(msg_str.is_null())) {
        zend_string_release(msg_str as *mut zend_string);
    }
    return ex;
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_exception_ex(
    mut exception_ce: *mut zend_class_entry,
    mut code: zend_long,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_object {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl, instead of using the raw format string as the
    // message (round-3 lossy version). Without this, every
    // ReflectionException message (e.g. `Class "%S" does not exist`)
    // is the literal format string with %S unsubstituted.
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut va = crate::zend_API::VaListImpl::from_va_list(args.clone());
    let mut msg_str: *mut zend_string =
        zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    obj = zend_throw_exception_zstr(exception_ce, msg_str, code);
    zend_string_release(msg_str as *mut zend_string);
    return obj;
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_error_exception(
    mut exception_ce: *mut zend_class_entry,
    mut message: *mut zend_string,
    mut code: zend_long,
    mut severity: ::core::ffi::c_int,
) -> *mut zend_object {
    let mut obj: *mut zend_object = zend_throw_exception_zstr(exception_ce, message, code);
    if crate::zend_type_core::throw_error_update_severity(
        crate::zend_type_core::ptr_is_present(exception_ce.is_null()),
        crate::zend_type_core::ptr_is_present(exception_ce.is_null())
            && crate::zend_type_core::value_is_nonzero(instanceof_function(exception_ce, zend_ce_error_exception) as ::core::ffi::c_int),
    ) {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut tmp;
        (*__z).value.lval = severity as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        zend_update_property_ex(
            zend_ce_error_exception,
            obj,
            *zend_known_strings.offset(ZEND_STR_SEVERITY as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut tmp,
        );
    }
    return obj;
}
unsafe extern "C" fn zend_error_va(
    mut type_0: ::core::ffi::c_int,
    mut file: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl, instead of using the raw format string as the
    // message (round-3 lossy version). Same root cause as
    // zend_throw_exception_ex above.
    let mut va = crate::zend_API::VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string =
        zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    zend_observer_error_notify(type_0, file, lineno, message);
    zend_error_cb.expect("non-null function pointer")(type_0, file, lineno, message);
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_exception_error(
    mut ex: *mut zend_object,
    mut severity: ::core::ffi::c_int,
) -> zend_result {
    let mut exception: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ce_exception: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut result: zend_result = FAILURE;
    let mut __z: *mut zval = &raw mut exception;
    (*__z).value.obj = ex as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    ce_exception = (*ex).ce as *mut zend_class_entry;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    zval_ptr_dtor(&raw mut executor_globals.last_fatal_error_backtrace);
    executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
    if crate::zend_type_core::exception_error_kind(
        ce_exception == zend_ce_parse_error,
        ce_exception == zend_ce_compile_error,
        false,
        false,
        false,
    ) == crate::zend_type_core::ExceptionErrorKind::ParseOrCompile
    {
        let mut message: *mut zend_string = zval_get_string(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        let mut file: *mut zend_string = zval_get_string(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        let mut line: zend_long = zval_get_long(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ));
        let mut type_0: ::core::ffi::c_int = crate::zend_type_core::exception_error_severity(
            ce_exception == zend_ce_parse_error,
        );
        zend_observer_error_notify(type_0, file, line as uint32_t, message);
        zend_error_cb.expect("non-null function pointer")(type_0, file, line as uint32_t, message);
        zend_string_release_ex(file as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(message as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    } else if crate::zend_type_core::exception_error_kind(
        false,
        false,
        instanceof_function(ce_exception, zend_ce_throwable),
        false,
        false,
    ) == crate::zend_type_core::ExceptionErrorKind::Throwable
    {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut file_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut line_0: zend_long = 0 as zend_long;
        zend_call_known_instance_method_with_0_params(
            (*(*ex).ce).__tostring as *mut zend_function,
            ex,
            &raw mut tmp,
        );
        if crate::zend_type_core::exception_error_tostring_usable(
            crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        ) {
            if crate::zend_type_core::exception_unwrap_reference(
                zval_get_type(&raw mut tmp) as ::core::ffi::c_int,
            ) {
                zend_unwrap_reference(&raw mut tmp);
            }
            if !crate::zend_type_core::exception_tostring_is_string(
                zval_get_type(&raw mut tmp) as ::core::ffi::c_int,
            ) {
                zend_error(
                    E_WARNING,
                    crate::zend_type_core::exception_tostring_not_string_format().as_ptr() as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce_exception).name).val as *mut ::core::ffi::c_char,
                );
            } else {
                zend_update_property_ex(
                    i_get_exception_base(ex),
                    ex,
                    *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
                        as *mut zend_string,
                    &raw mut tmp,
                );
            }
        }
        zval_ptr_dtor(&raw mut tmp);
        if crate::zend_type_core::exception_error_nested(crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())) {
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_0: *mut zval = &raw mut zv;
            (*__z_0).value.obj = executor_globals.exception as *mut zend_object;
            (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
            if crate::zend_type_core::exception_nested_reads_file(
                instanceof_function(ce_exception, zend_ce_exception),
                instanceof_function(ce_exception, zend_ce_error),
            ) {
                file_0 = zval_get_string(zend_read_property_ex(
                    i_get_exception_base(zv.value.obj),
                    zv.value.obj as *mut zend_object,
                    *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                        as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut rv,
                ) as *mut zval);
                line_0 = zval_get_long(zend_read_property_ex(
                    i_get_exception_base(zv.value.obj),
                    zv.value.obj as *mut zend_object,
                    *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                        as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut rv,
                ));
            }
            zend_error_va(
                E_WARNING,
                if crate::zend_type_core::exception_file_usable(
                    crate::zend_type_core::ptr_is_present(file_0.is_null()),
                    if crate::zend_type_core::ptr_is_absent(file_0.is_null()) { 0 } else { (*file_0).len },
                ) {
                    file_0
                } else {
                    ::core::ptr::null_mut::<zend_string>()
                },
                line_0 as uint32_t,
                crate::zend_type_core::exception_uncaught_nested_format().as_ptr() as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*zv.value.obj).ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*ce_exception).name).val as *mut ::core::ffi::c_char,
            );
            if crate::zend_type_core::ptr_is_present(file_0.is_null()) {
                zend_string_release_ex(file_0 as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            }
        }
        str = zval_get_string(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        file_0 = zval_get_string(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ) as *mut zval);
        line_0 = zval_get_long(zend_read_property_ex(
            i_get_exception_base(exception.value.obj),
            exception.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
            &raw mut rv,
        ));
        zend_error_va(
            crate::zend_type_core::exception_severity_dont_bail(severity),
            if crate::zend_type_core::exception_file_usable(
                crate::zend_type_core::ptr_is_present(file_0.is_null()),
                if crate::zend_type_core::ptr_is_absent(file_0.is_null()) { 0 } else { (*file_0).len },
            ) {
                file_0
            } else {
                ::core::ptr::null_mut::<zend_string>()
            },
            line_0 as uint32_t,
            crate::zend_type_core::exception_uncaught_format().as_ptr() as *const u8 as *const ::core::ffi::c_char,
            str,
        );
        zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        zend_string_release_ex(file_0 as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    } else if crate::zend_type_core::exception_error_kind(
        false,
        false,
        false,
        ce_exception == &raw mut zend_ce_unwind_exit,
        ce_exception == &raw mut zend_ce_graceful_exit,
    ) == crate::zend_type_core::ExceptionErrorKind::Uncaught
    {
        zend_error(
            severity,
            crate::zend_type_core::exception_uncaught_named_format().as_ptr() as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce_exception).name).val as *mut ::core::ffi::c_char,
        );
    }
    zend_object_release(ex);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_exception_uncaught_error(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    // NOTE (round 3): stable Rust cannot forward variadic arguments;
    // the raw format string is used as the prefix (see header).
    // Round 505: that lossy version is lifted — VaListImpl exists
    // (round 4, zend_API.rs), so forward into zend_vstrpprintf like
    // the C (zend_exceptions.c:1022-1026). The raw-format prefix
    // printed literal %s in "During inheritance of %s ..." fatals
    // (Zend exception_during_variance_autoload{,_2},
    // variance/loading_exception{1,2}).
    let mut args_impl = crate::zend_API::VaListImpl::from_va_list(args);
    let mut prefix: *mut zend_string =
        zend_vstrpprintf(0 as size_t, format, args_impl.as_va_list());
    let mut exception_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut exception_zv;
    let mut __o: *mut zend_object = executor_globals.exception;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    zend_clear_exception();
    let mut exception_str: *mut zend_string = zval_get_string(&raw mut exception_zv);
    zend_error_noreturn(
        E_ERROR,
        crate::zend_type_core::exception_uncaught_prefix_format().as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*prefix).val as *mut ::core::ffi::c_char,
        &raw mut (*exception_str).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_exception_object(mut exception: *mut zval) {
    if crate::zend_type_core::throw_object_missing(
        crate::zend_type_core::ptr_is_absent(exception.is_null()),
        if crate::zend_type_core::ptr_is_absent(exception.is_null()) {
            0
        } else {
            zval_get_type(exception) as ::core::ffi::c_int
        },
    ) {
        zend_error_noreturn(
            E_CORE_ERROR,
            crate::zend_type_core::throw_need_object_literal().as_ptr() as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    let mut exception_ce: *mut zend_class_entry =
        (*(*exception).value.obj).ce as *mut zend_class_entry;
    if crate::zend_type_core::throw_object_not_throwable(
        crate::zend_type_core::ptr_is_absent(exception_ce.is_null()),
        crate::zend_type_core::ptr_is_present(exception_ce.is_null()) && instanceof_function(exception_ce, zend_ce_throwable),
    ) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            crate::zend_type_core::throw_not_throwable_literal().as_ptr() as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(exception as *mut zval);
        return;
    }
    zend_throw_exception_internal((*exception).value.obj as *mut zend_object);
}
#[no_mangle]
pub unsafe extern "C" fn zend_create_unwind_exit() -> *mut zend_object {
    return zend_objects_new(&raw mut zend_ce_unwind_exit);
}
#[no_mangle]
pub unsafe extern "C" fn zend_create_graceful_exit() -> *mut zend_object {
    return zend_objects_new(&raw mut zend_ce_graceful_exit);
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_unwind_exit() {
    executor_globals.exception = zend_create_unwind_exit();
    executor_globals.opline_before_exception = (*executor_globals.current_execute_data).opline;
    (*executor_globals.current_execute_data).opline =
        &raw mut executor_globals.exception_op as *mut zend_op;
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_graceful_exit() {
    executor_globals.exception = zend_create_graceful_exit();
    executor_globals.opline_before_exception = (*executor_globals.current_execute_data).opline;
    (*executor_globals.current_execute_data).opline =
        &raw mut executor_globals.exception_op as *mut zend_op;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_unwind_exit(mut ex: *const zend_object) -> bool {
    return crate::zend_type_core::is_unwind_exit_ce((*ex).ce == &raw mut zend_ce_unwind_exit);
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_graceful_exit(mut ex: *const zend_object) -> bool {
    return crate::zend_type_core::is_graceful_exit_ce((*ex).ce == &raw mut zend_ce_graceful_exit);
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut arginfo_class_Throwable_getMessage: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Throwable_getCode: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Throwable_getLine: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Throwable_getTrace: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Throwable_getPrevious: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Exception___clone: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Exception___construct: [zend_internal_arg_info; 4] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 4];
static mut arginfo_class_Exception___wakeup: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_ErrorException___construct: [zend_internal_arg_info; 7] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 7];
static mut class_Throwable_methods: [zend_function_entry; 8] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut class_Exception_methods: [zend_function_entry; 12] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 12];
static mut class_ErrorException_methods: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_Error_methods: [zend_function_entry; 12] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 12];
unsafe extern "C" fn register_class_Throwable(
    mut class_entry_Stringable: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Throwable\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Throwable\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_Throwable_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Stringable);
    return class_entry;
}
unsafe extern "C" fn register_class_Exception(
    mut class_entry_Throwable: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Exception\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Exception\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_Exception_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Throwable);
    let mut property_message_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property_message_default_value;
    let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_message_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
    let mut property_string_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut property_string_default_value;
    let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_string_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_code_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut property_code_default_value;
    (*__z_1).value.lval = 0 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_code_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
    let mut property_file_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut property_file_default_value;
    let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z_2).value.str_0 = __s_1 as *mut zend_string;
    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_file_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_line_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut property_line_default_value;
    (*__z_3).value.lval = 0 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_line_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_trace_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut property_trace_default_value;
    (*__z_4).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
    (*__z_4).u1.type_info = IS_ARRAY as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_TRACE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_trace_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_previous_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_previous_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_previous_class_Throwable: *mut zend_string = zend_string_init(
        b"Throwable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_previous_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: property_previous_class_Throwable as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t,
        },
    );
    return class_entry;
}
unsafe extern "C" fn register_class_ErrorException(
    mut class_entry_Exception: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"ErrorException\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ErrorException\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_ErrorException_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Exception, 0 as uint32_t);
    let mut property_severity_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property_severity_default_value;
    (*__z).value.lval = ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_SEVERITY as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_severity_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    return class_entry;
}
unsafe extern "C" fn register_class_Error(
    mut class_entry_Throwable: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Error\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Error\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions =
        &raw const class_Error_methods as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Throwable);
    let mut property_message_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property_message_default_value;
    let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_message_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
    let mut property_string_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut property_string_default_value;
    let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_string_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_code_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut property_code_default_value;
    (*__z_1).value.lval = 0 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_CODE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_code_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
    let mut property_file_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut property_file_default_value;
    let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z_2).value.str_0 = __s_1 as *mut zend_string;
    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_file_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_line_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_line_default_value.u1.type_info = IS_UNDEF as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_line_default_value,
        ZEND_ACC_PROTECTED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_trace_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut property_trace_default_value;
    (*__z_3).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
    (*__z_3).u1.type_info = IS_ARRAY as uint32_t;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_TRACE as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_trace_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL,
            type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t,
        },
    );
    let mut property_previous_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_previous_default_value.u1.type_info = IS_NULL as uint32_t;
    let mut property_previous_class_Throwable: *mut zend_string = zend_string_init(
        b"Throwable\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        *zend_known_strings.offset(ZEND_STR_PREVIOUS as ::core::ffi::c_int as isize)
            as *mut zend_string,
        &raw mut property_previous_default_value,
        ZEND_ACC_PRIVATE,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: property_previous_class_Throwable as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t,
        },
    );
    return class_entry;
}
unsafe extern "C" fn register_class_CompileError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"CompileError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"CompileError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Error, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_ParseError(
    mut class_entry_CompileError: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"ParseError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ParseError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_CompileError,
        0 as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_TypeError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"TypeError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"TypeError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Error, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_ArgumentCountError(
    mut class_entry_TypeError: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"ArgumentCountError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ArgumentCountError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_TypeError, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_ValueError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"ValueError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ValueError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Error, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_ArithmeticError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"ArithmeticError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ArithmeticError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Error, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_DivisionByZeroError(
    mut class_entry_ArithmeticError: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"DivisionByZeroError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"DivisionByZeroError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_ArithmeticError,
        0 as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_UnhandledMatchError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"UnhandledMatchError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"UnhandledMatchError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Error, 0 as uint32_t);
    return class_entry;
}
unsafe extern "C" fn register_class_RequestParseBodyException(
    mut class_entry_Exception: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null::<zval>() as *mut zval,
        default_static_members_table: ::core::ptr::null::<zval>() as *mut zval,
        static_members_table__ptr: ::core::ptr::null::<zval>() as *mut zval,
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null::<zend_class_mutable_data>()
            as *mut zend_class_mutable_data,
        inheritance_cache: ::core::ptr::null::<zend_inheritance_cache_entry>()
            as *mut zend_inheritance_cache_entry,
        properties_info_table: ::core::ptr::null::<*mut _zend_property_info>()
            as *mut *mut _zend_property_info,
        constructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        destructor: ::core::ptr::null::<zend_function>() as *mut zend_function,
        clone: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __get: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __set: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __isset: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __call: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __callstatic: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __tostring: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __debugInfo: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __serialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        __unserialize: ::core::ptr::null::<zend_function>() as *mut zend_function,
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null::<zend_class_iterator_funcs>()
            as *mut zend_class_iterator_funcs,
        arrayaccess_funcs_ptr: ::core::ptr::null::<zend_class_arrayaccess_funcs>()
            as *mut zend_class_arrayaccess_funcs,
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry,
        },
        trait_names: ::core::ptr::null::<zend_class_name>() as *mut zend_class_name,
        trait_aliases: ::core::ptr::null::<*mut zend_trait_alias>() as *mut *mut zend_trait_alias,
        trait_precedences: ::core::ptr::null::<*mut zend_trait_precedence>()
            as *mut *mut zend_trait_precedence,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null::<HashTable>() as *mut HashTable,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"RequestParseBodyException\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"RequestParseBodyException\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Exception, 0 as uint32_t);
    return class_entry;
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if crate::zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 15234599563118894092;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 15234599563118894092;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        15234599563118894092 => {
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
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(mut dest: *mut smart_str, mut num: zend_long) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline]
unsafe extern "C" fn zend_observer_error_notify(
    mut type_0: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    mut error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    if zend_observer_errors_observed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _zend_observer_error_notify(type_0, error_filename, error_lineno, message);
    }
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_DONT_BAIL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    class_Error_methods = [
        _zend_function_entry {
            fname: b"__clone\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___clone
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___clone as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___wakeup
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___wakeup as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getMessage\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getMessage
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getCode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getCode as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getLine\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getLine
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getLine as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTrace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getTrace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getTrace as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getPrevious\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getPrevious
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getPrevious
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTraceAsString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getTraceAsString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__toString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___toString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Throwable_getMessage = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Throwable_getPrevious = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: b"Throwable\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                | (if 1 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Throwable_getTrace = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Throwable_getLine = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Throwable_getCode = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Exception___wakeup = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Exception___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"code\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"previous\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Throwable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_Exception___clone = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    class_ErrorException_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ErrorException___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ErrorException___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSeverity\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ErrorException_getSeverity
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getLine as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ErrorException___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"code\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"severity\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"E_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"line\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"previous\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Throwable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    class_Exception_methods = [
        _zend_function_entry {
            fname: b"__clone\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___clone
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___clone as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___wakeup
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Exception___wakeup as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getMessage\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getMessage
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getCode
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getCode as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getLine\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getLine
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getLine as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTrace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getTrace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getTrace as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getPrevious\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getPrevious
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getPrevious
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTraceAsString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception_getTraceAsString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__toString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Exception___toString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    class_Throwable_methods = [
        _zend_function_entry {
            fname: b"getMessage\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCode\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getCode as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getLine\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getLine as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTrace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getTrace as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getPrevious\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getPrevious
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getTraceAsString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_Throwable_getMessage
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
