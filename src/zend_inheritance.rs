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
pub struct _zend_encoding {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_parser_param {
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
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_error_at(
        type_0: ::core::ffi::c_int,
        filename: *mut zend_string,
        lineno: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_error_at_noreturn(
        type_0: ::core::ffi::c_int,
        filename: *mut zend_string,
        lineno: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_begin_record_errors();
    fn zend_emit_recorded_errors();
    fn zend_free_recorded_errors();
    fn function_add_ref(function: *mut zend_function);
    fn zend_function_dtor(zv: *mut zval);
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_type_to_string_resolved(
        type_0: zend_type,
        scope: *mut zend_class_entry,
    ) -> *mut zend_string;
    fn zend_add_magic_method(
        ce: *mut zend_class_entry,
        fptr: *mut zend_function,
        lcname: *mut zend_string,
    );
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_get_object_type_case(
        ce: *const zend_class_entry,
        upper_case: bool,
    ) -> *const ::core::ffi::c_char;
    fn zend_class_redeclaration_error(type_0: ::core::ffi::c_int, old_ce: *mut zend_class_entry);
    fn zend_map_ptr_new() -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_set_bucket_key(
        ht: *mut HashTable,
        p: *mut Bucket,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zend_hash_get_current_key_ex(
        ht: *const HashTable,
        str_index: *mut *mut zend_string,
        num_index: *mut zend_ulong,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_is_identical(op1: *const zval, op2: *const zval) -> bool;
    fn zend_class_implements_interface(
        class_ce: *const zend_class_entry,
        interface_ce: *const zend_class_entry,
    ) -> bool;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_lookup_class_ex(
        name: *mut zend_string,
        lcname: *mut zend_string,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_use_of_deprecated_trait(trait_0: *mut zend_class_entry, used_by: *const zend_string);
    fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;
    fn zend_fetch_class_by_name(
        class_name: *mut zend_string,
        lcname: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    static mut zend_ce_stringable: *mut zend_class_entry;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn zend_exception_uncaught_error(prefix: *const ::core::ffi::c_char, ...) -> !;
    fn zend_get_attribute_str(
        attributes: *mut HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zend_attribute;
    fn zend_verify_enum(ce: *const zend_class_entry);
    fn zend_enum_register_funcs(ce: *mut zend_class_entry);
    static mut zend_observer_class_linked_observed: bool;
    fn _zend_observer_class_linked_notify(ce: *mut zend_class_entry, name: *mut zend_string);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type_list {
    pub num_types: uint32_t,
    pub types: [zend_type; 1],
}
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
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_zval {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub val: zval,
}
pub type zend_ast_zval = _zend_ast_zval;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type prop_variance = ::core::ffi::c_uint;
pub const PROP_CONTRAVARIANT: prop_variance = 2;
pub const PROP_COVARIANT: prop_variance = 1;
pub const PROP_INVARIANT: prop_variance = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct variance_obligation {
    pub type_0: C2RustUnnamed_20,
    pub c2rust_unnamed: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub dependency_ce: *mut zend_class_entry,
    pub c2rust_unnamed: C2RustUnnamed_19,
    pub c2rust_unnamed_0: C2RustUnnamed_18,
    pub c2rust_unnamed_1: C2RustUnnamed_17,
    pub c2rust_unnamed_2: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub hooked_prop: *const zend_property_info,
    pub hook_func: *const zend_function,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub const_name: *const zend_string,
    pub parent_const: *const zend_class_constant,
    pub child_const: *const zend_class_constant,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub parent_prop: *const zend_property_info,
    pub child_prop: *const zend_property_info,
    pub variance: prop_variance,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub parent_fn: zend_function,
    pub child_fn: zend_function,
    pub child_scope: *mut zend_class_entry,
    pub parent_scope: *mut zend_class_entry,
}
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const OBLIGATION_PROPERTY_HOOK: C2RustUnnamed_20 = 4;
pub const OBLIGATION_CLASS_CONSTANT_COMPATIBILITY: C2RustUnnamed_20 = 3;
pub const OBLIGATION_PROPERTY_COMPATIBILITY: C2RustUnnamed_20 = 2;
pub const OBLIGATION_COMPATIBILITY: C2RustUnnamed_20 = 1;
pub const OBLIGATION_DEPENDENCY: C2RustUnnamed_20 = 0;
pub const INHERITANCE_UNRESOLVED: inheritance_status = -1;
pub type zend_inheritance_status = inheritance_status;
pub type inheritance_status = ::core::ffi::c_int;
pub const INHERITANCE_SUCCESS: inheritance_status = 2;
pub const INHERITANCE_WARNING: inheritance_status = 1;
pub const INHERITANCE_ERROR: inheritance_status = 0;
pub type zend_attribute = _zend_attribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type zend_abstract_info = _zend_abstract_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_abstract_info {
    pub afn: [*const zend_function; 4],
    pub cnt: ::core::ffi::c_int,
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
        // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LITERAL_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_KIND_MASK: ::core::ffi::c_uint =
    _ZEND_TYPE_LIST_BIT | _ZEND_TYPE_NAME_BIT | _ZEND_TYPE_LITERAL_NAME_BIT;
pub const _ZEND_TYPE_ARENA_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 20 as ::core::ffi::c_int;
pub const _ZEND_TYPE_INTERSECTION_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 19 as ::core::ffi::c_int;
pub const _ZEND_TYPE_MAY_BE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_CALLABLE: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_STATIC: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const IS_NEVER: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_MASK: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zstr_has_ce_cache(mut s: *const zend_string) -> bool {
    let mut type_info: uint32_t = zend_atomic_load_acquire_32(&raw const (*s).gc.u.type_info);
    return type_info & (IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t != 0 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const IS_PROP_UNINIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_CHANGED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_EXPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_OVERRIDE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_IMPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_CONSTANTS_UPDATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_HAS_STATIC_IN_METHODS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_PARENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_INTERFACES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_UNRESOLVED_VARIANCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int;
pub const ZEND_ACC_NEARLY_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_READONLY_PROPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHEABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_STATICS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_FILE_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_CTOR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_ACC_ARENA_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_PPP_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC | ZEND_ACC_PROTECTED | ZEND_ACC_PRIVATE;
pub const ZEND_ACC_PPP_SET_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC_SET | ZEND_ACC_PROTECTED_SET | ZEND_ACC_PRIVATE_SET;
#[inline(always)]
unsafe extern "C" fn zend_visibility_to_set_visibility(mut visibility: uint32_t) -> uint32_t {
    match visibility {
        1 => return ZEND_ACC_PUBLIC_SET as uint32_t,
        2 => return ZEND_ACC_PROTECTED_SET as uint32_t,
        4 => return ZEND_ACC_PRIVATE_SET as uint32_t,
        _ => {
            unreachable!();
        }
    };
}
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_STRUCT_SIZE: usize = (::core::mem::size_of::<*mut zend_function>()
    as usize)
    .wrapping_mul(ZEND_PROPERTY_HOOK_COUNT as usize);
pub const ZEND_VIRTUAL_PROPERTY_OFFSET: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
pub const ZEND_FETCH_CLASS_INTERFACE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_TRAIT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_EXCEPTION: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_ALLOW_UNLINKED: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_ALLOW_NEARLY_LINKED: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const _ZEND_SEND_MODE_SHIFT: ::core::ffi::c_int = _ZEND_TYPE_EXTRA_FLAGS_SHIFT;
pub const _ZEND_IS_VARIADIC_BIT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << _ZEND_TYPE_EXTRA_FLAGS_SHIFT + 2 as ::core::ffi::c_int;
pub const _ZEND_IS_TENTATIVE_BIT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << _ZEND_TYPE_EXTRA_FLAGS_SHIFT + 4 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_INTERNAL_CLASSES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_OTHER_FILES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_COMPILE_PRELOAD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_get_zval(mut ast: *mut zend_ast) -> *mut zval {
    return &raw mut (*(ast as *mut zend_ast_zval)).val;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_str(mut ast: *mut zend_ast) -> *mut zend_string {
    let mut zv: *const zval = zend_ast_get_zval(ast);
    return (*zv).value.str_0 as *mut zend_string;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_constant_name(mut ast: *mut zend_ast) -> *mut zend_string {
    return (*(ast as *mut zend_ast_zval)).val.value.str_0 as *mut zend_string;
}
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_RECV_INIT: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_object_type(
    mut ce: *const zend_class_entry,
) -> *const ::core::ffi::c_char {
    return zend_get_object_type_case(ce, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_get_object_type_uc(
    mut ce: *const zend_class_entry,
) -> *const ::core::ffi::c_char {
    return zend_get_object_type_case(ce, true_0 != 0);
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(mut ht: *const HashTable, mut h: zend_ulong) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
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
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_new_ptr(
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
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if crate::zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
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
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.ptr = ptr;
    (*p).val.u1.type_info = IS_PTR as uint32_t;
    if !key_guaranteed_interned
        && crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut zval {
    return _zend_hash_append_ptr_ex(ht, key, ptr, 0 as ::core::ffi::c_int != 0);
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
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
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn fast_is_identical_function(mut op1: *mut zval, mut op2: *mut zval) -> bool {
    if zval_get_type(op1) as ::core::ffi::c_int != zval_get_type(op2) as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int != 0;
    } else if zval_get_type(op1) as ::core::ffi::c_int <= IS_TRUE {
        return 1 as ::core::ffi::c_int != 0;
    }
    return zend_is_identical(op1, op2);
}
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if 0 != 0 {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub static mut zend_inheritance_cache_get: Option<
    unsafe extern "C" fn(
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut *mut zend_class_entry,
    ) -> *mut zend_class_entry,
> = None;
#[no_mangle]
pub static mut zend_inheritance_cache_add: Option<
    unsafe extern "C" fn(
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut *mut zend_class_entry,
        *mut HashTable,
    ) -> *mut zend_class_entry,
> = None;
unsafe extern "C" fn zend_type_list_copy_ctor(
    parent_type: *mut zend_type,
    mut use_arena: bool,
    mut persistent: bool,
) {
    let old_list: *const zend_type_list = (*parent_type).ptr as *mut zend_type_list;
    let mut size: size_t = (::core::mem::size_of::<zend_type_list>() as size_t).wrapping_add(
        ((*old_list).num_types.wrapping_sub(1 as uint32_t) as size_t)
            .wrapping_mul(::core::mem::size_of::<zend_type>() as size_t),
    );
    let mut new_list: *mut zend_type_list = (if crate::zend_type_core::value_is_nonzero(use_arena as ::core::ffi::c_int) {
        zend_arena_alloc(&raw mut compiler_globals.arena, size)
    } else if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
    }) as *mut zend_type_list;
    memcpy(
        new_list as *mut ::core::ffi::c_void,
        old_list as *const ::core::ffi::c_void,
        size,
    );
    (*parent_type).ptr = new_list as *mut ::core::ffi::c_void;
    (*parent_type).type_mask =
        ((*parent_type).type_mask as ::core::ffi::c_uint & !_ZEND_TYPE_KIND_MASK) as uint32_t;
    (*parent_type).type_mask = ((*parent_type).type_mask as ::core::ffi::c_uint
        | (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int)
        as uint32_t;
    if use_arena {
        (*parent_type).type_mask =
            ((*parent_type).type_mask as ::core::ffi::c_uint | _ZEND_TYPE_ARENA_BIT) as uint32_t;
    }
    let mut list_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _list: *mut zend_type = &raw mut (*new_list).types as *mut zend_type;
    let mut _end: *const zend_type = _list.offset((*new_list).num_types as isize);
    while _list < _end as *mut zend_type {
        list_type = _list;
        zend_type_copy_ctor(list_type, use_arena, persistent);
        _list = _list.offset(1);
    }
}
unsafe extern "C" fn zend_type_copy_ctor(
    type_0: *mut zend_type,
    mut use_arena: bool,
    mut persistent: bool,
) {
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        zend_type_list_copy_ctor(type_0, use_arena, persistent);
    } else if (*type_0).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
        zend_string_addref((*type_0).ptr as *mut zend_string);
    }
}
unsafe extern "C" fn zend_duplicate_internal_function(
    mut func: *const zend_function,
    mut ce: *const zend_class_entry,
) -> *mut zend_function {
    let mut new_function: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if ((*ce).type_0 as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        new_function = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<zend_internal_function>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<zend_internal_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_internal_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_internal_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_internal_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_internal_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            new_function as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
    } else {
        new_function = zend_arena_alloc(
            &raw mut compiler_globals.arena,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        ) as *mut zend_function;
        memcpy(
            new_function as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*new_function).common.fn_flags |= ZEND_ACC_ARENA_ALLOCATED as uint32_t;
    }
    if crate::zend_type_core::ptr_is_present((*new_function).common.function_name.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_addref((*new_function).common.function_name as *mut zend_string);
    }
    return new_function;
}
#[inline(always)]
unsafe extern "C" fn zend_duplicate_function(
    mut func: *mut zend_function,
    mut ce: *const zend_class_entry,
) -> *mut zend_function {
    if (crate::zend_type_core::value_is_one((*func).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return zend_duplicate_internal_function(func, ce);
    } else {
        if crate::zend_type_core::ptr_is_present((*func).op_array.refcount.is_null()) {
            *(*func).op_array.refcount = (*(*func).op_array.refcount).wrapping_add(1);
        }
        if crate::zend_type_core::ptr_is_present((*func).op_array.function_name.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_string_addref((*func).op_array.function_name as *mut zend_string);
        }
        return func;
    };
}
unsafe extern "C" fn do_inherit_parent_constructor(mut ce: *mut zend_class_entry) {
    let mut parent: *mut zend_class_entry = (*ce).c2rust_unnamed.parent as *mut zend_class_entry;
    (*ce).c2rust_unnamed_0.create_object = (*parent).c2rust_unnamed_0.create_object;
    if (*ce).get_iterator.is_none() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).get_iterator = (*parent).get_iterator;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__get.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__get = (*parent).__get;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__set.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__set = (*parent).__set;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__unset.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__unset = (*parent).__unset;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__isset.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__isset = (*parent).__isset;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__call.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__call = (*parent).__call;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__callstatic.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__callstatic = (*parent).__callstatic;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__tostring.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__tostring = (*parent).__tostring;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).clone.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).clone = (*parent).clone;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__serialize.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__serialize = (*parent).__serialize;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__unserialize.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__unserialize = (*parent).__unserialize;
    }
    if (*ce).serialize.is_none() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).serialize = (*parent).serialize;
    }
    if (*ce).unserialize.is_none() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).unserialize = (*parent).unserialize;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).destructor.is_null()) {
        (*ce).destructor = (*parent).destructor;
    }
    if crate::zend_type_core::ptr_is_absent((*ce).__debugInfo.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*ce).__debugInfo = (*parent).__debugInfo;
    }
    if crate::zend_type_core::ptr_is_present((*ce).constructor.is_null()) {
        if crate::zend_type_core::ptr_is_present((*parent).constructor.is_null())
            && ((*(*parent).constructor).common.fn_flags
                & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            zend_error_noreturn(
                E_ERROR,
                b"Cannot override final %s::%s() with %s::%s()\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*parent).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*(*parent).constructor).common.function_name).val
                    as *mut ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*(*ce).constructor).common.function_name).val
                    as *mut ::core::ffi::c_char,
            );
        }
        return;
    }
    (*ce).constructor = (*parent).constructor;
}
#[no_mangle]
pub unsafe extern "C" fn zend_visibility_string(
    mut fn_flags: uint32_t,
) -> *mut ::core::ffi::c_char {
    if crate::zend_type_core::flags_any_set(fn_flags, ZEND_ACC_PUBLIC as uint32_t) {
        return b"public\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    } else if crate::zend_type_core::flags_any_set(fn_flags, ZEND_ACC_PRIVATE as uint32_t) {
        return b"private\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    } else {
        return b"protected\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    };
}
unsafe extern "C" fn zend_asymmetric_visibility_string(
    mut fn_flags: uint32_t,
) -> *const ::core::ffi::c_char {
    if crate::zend_type_core::flags_any_set(fn_flags, ZEND_ACC_PRIVATE_SET as uint32_t) {
        return b"private(set)\0" as *const u8 as *const ::core::ffi::c_char;
    } else if crate::zend_type_core::flags_any_set(fn_flags, ZEND_ACC_PROTECTED_SET as uint32_t) {
        return b"protected(set)\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        return b"omitted\0" as *const u8 as *const ::core::ffi::c_char;
    };
}
unsafe extern "C" fn resolve_class_name(
    mut scope: *const zend_class_entry,
    mut name: *mut zend_string,
) -> *mut zend_string {
    if (*name).len
        == (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len,
        ) == 0
        && crate::zend_type_core::ptr_is_present((*scope).c2rust_unnamed.parent.is_null())
    {
        if crate::zend_type_core::flags_any_set((*scope).ce_flags, ZEND_ACC_RESOLVED_PARENT as uint32_t) {
            return (*(*scope).c2rust_unnamed.parent).name;
        } else {
            return (*scope).c2rust_unnamed.parent_name;
        }
    } else if (*name).len
        == (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).val
                as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len,
        ) == 0
    {
        return (*scope).name;
    } else {
        return name;
    };
}
unsafe extern "C" fn class_visible(mut ce: *const zend_class_entry) -> bool {
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        return crate::zend_type_core::flags_are_clear(compiler_globals.compiler_options, ZEND_COMPILE_IGNORE_INTERNAL_CLASSES as uint32_t);
    } else {
        return crate::zend_type_core::flags_are_clear(compiler_globals.compiler_options, ZEND_COMPILE_IGNORE_OTHER_FILES as uint32_t)
            || (*ce).info.user.filename == compiler_globals.compiled_filename;
    };
}
#[inline(always)]
unsafe extern "C" fn register_unresolved_class(mut name: *mut zend_string) {
    if crate::zend_type_core::ptr_is_absent(compiler_globals.delayed_autoloads.is_null()) {
        compiler_globals.delayed_autoloads = (if 0 != 0 {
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
            compiler_globals.delayed_autoloads,
            0 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    zend_hash_add_empty_element(compiler_globals.delayed_autoloads, name as *mut zend_string);
}
unsafe extern "C" fn lookup_class_ex(
    mut scope: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut register_unresolved: bool,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut in_preload: bool =
        crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_PRELOAD as uint32_t);
    if (!executor_globals.active && !in_preload) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut lc_name: *mut zend_string = zend_string_tolower(name);
        ce = zend_hash_find_ptr(compiler_globals.class_table, lc_name as *mut zend_string)
            as *mut zend_class_entry;
        zend_string_release(lc_name as *mut zend_string);
        if crate::zend_type_core::value_is_nonzero(register_unresolved as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_absent(ce.is_null()) {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"%s must be registered before %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
            );
        }
        return ce;
    }
    ce = zend_lookup_class_ex(
        name,
        ::core::ptr::null_mut::<zend_string>(),
        (ZEND_FETCH_CLASS_ALLOW_UNLINKED | ZEND_FETCH_CLASS_NO_AUTOLOAD) as uint32_t,
    );
    if !compiler_globals.in_compilation || crate::zend_type_core::value_is_nonzero(in_preload as ::core::ffi::c_int) {
        if crate::zend_type_core::ptr_is_present(ce.is_null()) {
            return ce;
        }
        if register_unresolved {
            register_unresolved_class(name);
        }
    } else {
        if crate::zend_type_core::ptr_is_present(ce.is_null()) && crate::zend_type_core::value_is_nonzero(class_visible(ce) as ::core::ffi::c_int) {
            return ce;
        }
        if (*(*scope).name).len == (*name).len
            && zend_binary_strcasecmp(
                &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
                (*(*scope).name).len,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
                (*name).len,
            ) == 0
        {
            return scope;
        }
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
unsafe extern "C" fn lookup_class(
    mut scope: *mut zend_class_entry,
    mut name: *mut zend_string,
) -> *mut zend_class_entry {
    return lookup_class_ex(scope, name, false_0 != 0);
}
unsafe extern "C" fn unlinked_instanceof(
    mut ce1: *const zend_class_entry,
    mut ce2: *const zend_class_entry,
) -> bool {
    if ce1 == ce2 {
        return 1 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::flags_any_set((*ce1).ce_flags, ZEND_ACC_LINKED as uint32_t) {
        return instanceof_function(ce1, ce2);
    }
    if crate::zend_type_core::ptr_is_present((*ce1).c2rust_unnamed.parent.is_null()) {
        let mut parent_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        if crate::zend_type_core::flags_any_set((*ce1).ce_flags, ZEND_ACC_RESOLVED_PARENT as uint32_t) {
            parent_ce = (*ce1).c2rust_unnamed.parent as *mut zend_class_entry;
        } else {
            parent_ce = zend_lookup_class_ex(
                (*ce1).c2rust_unnamed.parent_name,
                ::core::ptr::null_mut::<zend_string>(),
                (ZEND_FETCH_CLASS_ALLOW_UNLINKED | ZEND_FETCH_CLASS_NO_AUTOLOAD) as uint32_t,
            );
        }
        if crate::zend_type_core::ptr_is_present(parent_ce.is_null()) && crate::zend_type_core::value_is_nonzero(unlinked_instanceof(parent_ce, ce2) as ::core::ffi::c_int) {
            return 1 as ::core::ffi::c_int != 0;
        }
    }
    if crate::zend_type_core::value_is_nonzero((*ce1).num_interfaces) {
        let mut i: uint32_t = 0;
        if crate::zend_type_core::flags_any_set((*ce1).ce_flags, ZEND_ACC_RESOLVED_INTERFACES as uint32_t) {
            i = 0 as uint32_t;
            while i < (*ce1).num_interfaces {
                if unlinked_instanceof(*(*ce1).c2rust_unnamed_1.interfaces.offset(i as isize), ce2)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                i = i.wrapping_add(1);
            }
        } else {
            i = 0 as uint32_t;
            while i < (*ce1).num_interfaces {
                let mut ce: *const zend_class_entry = zend_lookup_class_ex(
                    (*(*ce1).c2rust_unnamed_1.interface_names.offset(i as isize)).name,
                    (*(*ce1).c2rust_unnamed_1.interface_names.offset(i as isize)).lc_name,
                    (ZEND_FETCH_CLASS_ALLOW_UNLINKED | ZEND_FETCH_CLASS_NO_AUTOLOAD) as uint32_t,
                );
                if crate::zend_type_core::ptr_is_present(ce.is_null())
                    && ce != ce1
                    && crate::zend_type_core::value_is_nonzero(unlinked_instanceof(ce, ce2) as ::core::ffi::c_int)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                i = i.wrapping_add(1);
            }
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zend_type_permits_self(
    type_0: zend_type,
    mut scope: *const zend_class_entry,
    mut self_0: *mut zend_class_entry,
) -> bool {
    if crate::zend_type_core::flags_any_set(type_0.type_mask, MAY_BE_OBJECT as uint32_t) {
        return 1 as ::core::ffi::c_int != 0;
    }
    let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if type_0.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = type_0.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut name: *mut zend_string =
                resolve_class_name(scope, (*single_type).ptr as *mut zend_string);
            let mut ce: *const zend_class_entry = lookup_class(self_0, name);
            if crate::zend_type_core::ptr_is_present(ce.is_null()) && crate::zend_type_core::value_is_nonzero(unlinked_instanceof(self_0, ce) as ::core::ffi::c_int) {
                return 1 as ::core::ffi::c_int != 0;
            }
        }
        _cur = _cur.offset(1);
        if !(_cur < _end) {
            break;
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn track_class_dependency(
    mut ce: *mut zend_class_entry,
    mut class_name: *mut zend_string,
) {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if crate::zend_type_core::ptr_is_absent(compiler_globals.current_linking_class.is_null())
        || ce == compiler_globals.current_linking_class
    {
        return;
    } else if (*class_name).len
        == (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
            (*class_name).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).val
                as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len,
        ) == 0
        || (*class_name).len
            == (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len
            && zend_binary_strcasecmp(
                &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                (*class_name).len,
                &raw mut (**zend_known_strings
                    .offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
                (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len,
            ) == 0
    {
        return;
    }
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        return;
    }
    ht = (*compiler_globals.current_linking_class).inheritance_cache as *mut HashTable;
    if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
        || crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
    {
        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
            zend_hash_destroy(ht);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        ht as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        ht as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree(ht as *mut ::core::ffi::c_void);
            }
            (*compiler_globals.current_linking_class).inheritance_cache =
                ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
        }
        (*compiler_globals.current_linking_class).ce_flags &= !ZEND_ACC_CACHEABLE as uint32_t;
        compiler_globals.current_linking_class = ::core::ptr::null_mut::<zend_class_entry>();
        return;
    }
    if crate::zend_type_core::ptr_is_absent(ht.is_null()) {
        ht = (if 0 != 0 {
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
        _zend_hash_init(ht, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
        (*compiler_globals.current_linking_class).inheritance_cache =
            ht as *mut zend_inheritance_cache_entry;
    }
    zend_hash_add_ptr(
        ht,
        class_name as *mut zend_string,
        ce as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn zend_is_intersection_subtype_of_class(
    mut fe_scope: *mut zend_class_entry,
    fe_type: zend_type,
    mut proto_scope: *mut zend_class_entry,
    mut proto_class_name: *mut zend_string,
    mut proto_ce: *mut zend_class_entry,
) -> inheritance_status {
    let mut have_unresolved: bool = false_0 != 0;
    let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if fe_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = fe_type.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const fe_type;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        let mut fe_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut fe_class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            fe_class_name = resolve_class_name(fe_scope, (*single_type).ptr as *mut zend_string);
            if (*fe_class_name).len == (*proto_class_name).len
                && zend_binary_strcasecmp(
                    &raw mut (*fe_class_name).val as *mut ::core::ffi::c_char,
                    (*fe_class_name).len,
                    &raw mut (*proto_class_name).val as *mut ::core::ffi::c_char,
                    (*proto_class_name).len,
                ) == 0
            {
                return INHERITANCE_SUCCESS;
            }
            if crate::zend_type_core::ptr_is_absent(proto_ce.is_null()) {
                proto_ce = lookup_class(proto_scope, proto_class_name);
            }
            fe_ce = lookup_class(fe_scope, fe_class_name);
            if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) || crate::zend_type_core::ptr_is_absent(proto_ce.is_null()) {
                have_unresolved = true_0 != 0;
            } else if unlinked_instanceof(fe_ce, proto_ce) {
                track_class_dependency(fe_ce, fe_class_name);
                track_class_dependency(proto_ce, proto_class_name);
                return INHERITANCE_SUCCESS;
            }
            _cur = _cur.offset(1);
            if !(_cur < _end) {
                break;
            }
        } else {
            unreachable!();
        }
    }
    return (if crate::zend_type_core::value_is_nonzero(have_unresolved as ::core::ffi::c_int) {
        INHERITANCE_UNRESOLVED as ::core::ffi::c_int
    } else {
        INHERITANCE_ERROR as ::core::ffi::c_int
    }) as inheritance_status;
}
unsafe extern "C" fn get_class_from_type(
    mut scope: *const zend_class_entry,
    single_type: zend_type,
) -> *mut zend_string {
    if single_type.type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
        return resolve_class_name(scope, single_type.ptr as *mut zend_string);
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe extern "C" fn register_unresolved_classes(
    mut scope: *mut zend_class_entry,
    type_0: zend_type,
) {
    let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if type_0.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = type_0.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        if (*single_type).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            register_unresolved_classes(scope, *single_type);
        } else if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut class_name: *mut zend_string =
                resolve_class_name(scope, (*single_type).ptr as *mut zend_string);
            lookup_class_ex(scope, class_name, true_0 != 0);
        }
        _cur = _cur.offset(1);
        if !(_cur < _end) {
            break;
        }
    }
}
unsafe extern "C" fn zend_is_intersection_subtype_of_type(
    mut fe_scope: *mut zend_class_entry,
    fe_type: zend_type,
    mut proto_scope: *mut zend_class_entry,
    proto_type: zend_type,
) -> inheritance_status {
    let mut have_unresolved: bool = false_0 != 0;
    let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut proto_type_mask: uint32_t = proto_type.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t;
    if crate::zend_type_core::flags_any_set(proto_type_mask, MAY_BE_OBJECT as uint32_t) {
        let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
        let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
        if fe_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            let mut _list: *mut zend_type_list = fe_type.ptr as *mut zend_type_list;
            _cur = &raw mut (*_list).types as *mut zend_type;
            _end = _cur.offset((*_list).num_types as isize);
        } else {
            _cur = &raw const fe_type;
            _end = _cur.offset(1 as ::core::ffi::c_int as isize);
        }
        loop {
            single_type = _cur;
            let mut fe_class_name: *mut zend_string = get_class_from_type(fe_scope, *single_type);
            if crate::zend_type_core::ptr_is_present(fe_class_name.is_null()) {
                let mut fe_ce: *mut zend_class_entry = lookup_class(fe_scope, fe_class_name);
                if crate::zend_type_core::ptr_is_present(fe_ce.is_null()) {
                    track_class_dependency(fe_ce, fe_class_name);
                    return INHERITANCE_SUCCESS;
                } else {
                    have_unresolved = true_0 != 0;
                }
            }
            _cur = _cur.offset(1);
            if !(_cur < _end) {
                break;
            }
        }
    }
    let mut early_exit_status: inheritance_status =
        (if proto_type.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
            INHERITANCE_ERROR as ::core::ffi::c_int
        } else {
            INHERITANCE_SUCCESS as ::core::ffi::c_int
        }) as inheritance_status;
    let mut _cur_0: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end_0: *const zend_type = ::core::ptr::null::<zend_type>();
    if proto_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list_0: *mut zend_type_list = proto_type.ptr as *mut zend_type_list;
        _cur_0 = &raw mut (*_list_0).types as *mut zend_type;
        _end_0 = _cur_0.offset((*_list_0).num_types as isize);
    } else {
        _cur_0 = &raw const proto_type;
        _end_0 = _cur_0.offset(1 as ::core::ffi::c_int as isize);
    }
    let mut current_block_35: u64;
    loop {
        single_type = _cur_0;
        let mut status: inheritance_status = INHERITANCE_ERROR;
        if (*single_type).type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
            status =
                zend_is_intersection_subtype_of_type(fe_scope, fe_type, proto_scope, *single_type);
            current_block_35 = 2873832966593178012;
        } else {
            let mut proto_class_name: *mut zend_string =
                get_class_from_type(proto_scope, *single_type);
            if crate::zend_type_core::ptr_is_absent(proto_class_name.is_null()) {
                current_block_35 = 13550086250199790493;
            } else {
                let mut proto_ce: *mut zend_class_entry =
                    ::core::ptr::null_mut::<zend_class_entry>();
                status = zend_is_intersection_subtype_of_class(
                    fe_scope,
                    fe_type,
                    proto_scope,
                    proto_class_name,
                    proto_ce,
                );
                current_block_35 = 2873832966593178012;
            }
        }
        match current_block_35 {
            2873832966593178012 => {
                if status as ::core::ffi::c_int == early_exit_status as ::core::ffi::c_int {
                    return status;
                }
                if status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int {
                    have_unresolved = true_0 != 0;
                }
            }
            _ => {}
        }
        _cur_0 = _cur_0.offset(1);
        if !(_cur_0 < _end_0) {
            break;
        }
    }
    if have_unresolved {
        return INHERITANCE_UNRESOLVED;
    }
    return (if early_exit_status as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int {
        INHERITANCE_SUCCESS as ::core::ffi::c_int
    } else {
        INHERITANCE_ERROR as ::core::ffi::c_int
    }) as inheritance_status;
}
#[no_mangle]
pub unsafe extern "C" fn zend_perform_covariant_type_check(
    mut fe_scope: *mut zend_class_entry,
    fe_type: zend_type,
    mut proto_scope: *mut zend_class_entry,
    proto_type: zend_type,
) -> inheritance_status {
    if proto_type.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t == MAY_BE_ANY as uint32_t
        && !(fe_type.type_mask & (1 as uint32_t) << 14 as ::core::ffi::c_int != 0 as uint32_t)
    {
        return INHERITANCE_SUCCESS;
    }
    let mut fe_type_mask: uint32_t = fe_type.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t;
    let mut proto_type_mask: uint32_t = proto_type.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t;
    let mut added_types: uint32_t = fe_type_mask & !proto_type_mask;
    if crate::zend_type_core::value_is_nonzero(added_types) {
        if crate::zend_type_core::flags_any_set(added_types, MAY_BE_STATIC as uint32_t)
            && crate::zend_type_core::value_is_nonzero(zend_type_permits_self(proto_type, proto_scope, fe_scope) as ::core::ffi::c_int)
        {
            added_types &= !MAY_BE_STATIC as uint32_t;
        }
        if added_types == MAY_BE_NEVER as uint32_t {
            return INHERITANCE_SUCCESS;
        }
        if crate::zend_type_core::value_is_nonzero(added_types) {
            return INHERITANCE_ERROR;
        }
    }
    let mut early_exit_status: inheritance_status = INHERITANCE_ERROR;
    let mut have_unresolved: bool = false_0 != 0;
    if fe_type.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
        early_exit_status =
            (if proto_type.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
                INHERITANCE_ERROR as ::core::ffi::c_int
            } else {
                INHERITANCE_SUCCESS as ::core::ffi::c_int
            }) as inheritance_status;
        let mut status: inheritance_status =
            zend_is_intersection_subtype_of_type(fe_scope, fe_type, proto_scope, proto_type);
        if status as ::core::ffi::c_int == early_exit_status as ::core::ffi::c_int {
            return status;
        }
        if status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int {
            have_unresolved = true_0 != 0;
        }
    } else {
        early_exit_status = INHERITANCE_ERROR;
        let mut single_type: *const zend_type = ::core::ptr::null::<zend_type>();
        let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
        let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
        if fe_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            let mut _list: *mut zend_type_list = fe_type.ptr as *mut zend_type_list;
            _cur = &raw mut (*_list).types as *mut zend_type;
            _end = _cur.offset((*_list).num_types as isize);
        } else {
            _cur = &raw const fe_type;
            _end = _cur.offset(1 as ::core::ffi::c_int as isize);
        }
        let mut current_block_40: u64;
        loop {
            single_type = _cur;
            let mut status_0: inheritance_status = INHERITANCE_ERROR;
            if (*single_type).type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
                status_0 = zend_is_intersection_subtype_of_type(
                    fe_scope,
                    *single_type,
                    proto_scope,
                    proto_type,
                );
                current_block_40 = 9520865839495247062;
            } else {
                let mut fe_class_name: *mut zend_string =
                    get_class_from_type(fe_scope, *single_type);
                if crate::zend_type_core::ptr_is_absent(fe_class_name.is_null()) {
                    current_block_40 = 13550086250199790493;
                } else {
                    status_0 = zend_is_class_subtype_of_type(
                        fe_scope,
                        fe_class_name,
                        proto_scope,
                        proto_type,
                    );
                    current_block_40 = 9520865839495247062;
                }
            }
            match current_block_40 {
                9520865839495247062 => {
                    if status_0 as ::core::ffi::c_int == early_exit_status as ::core::ffi::c_int {
                        return status_0;
                    }
                    if status_0 as ::core::ffi::c_int
                        == INHERITANCE_UNRESOLVED as ::core::ffi::c_int
                    {
                        have_unresolved = true_0 != 0;
                    }
                }
                _ => {}
            }
            _cur = _cur.offset(1);
            if !(_cur < _end) {
                break;
            }
        }
    }
    if !have_unresolved {
        return (if early_exit_status as ::core::ffi::c_int
            == INHERITANCE_ERROR as ::core::ffi::c_int
        {
            INHERITANCE_SUCCESS as ::core::ffi::c_int
        } else {
            INHERITANCE_ERROR as ::core::ffi::c_int
        }) as inheritance_status;
    }
    register_unresolved_classes(fe_scope, fe_type);
    register_unresolved_classes(proto_scope, proto_type);
    return INHERITANCE_UNRESOLVED;
}
unsafe extern "C" fn zend_do_perform_arg_type_hint_check(
    mut fe_scope: *mut zend_class_entry,
    mut fe_arg_info: *mut zend_arg_info,
    mut proto_scope: *mut zend_class_entry,
    mut proto_arg_info: *mut zend_arg_info,
) -> inheritance_status {
    if !((*fe_arg_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
        || (*fe_arg_info).type_0.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t
            == MAY_BE_ANY as uint32_t
    {
        return INHERITANCE_SUCCESS;
    }
    if !((*proto_arg_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
        return INHERITANCE_ERROR;
    }
    return zend_perform_covariant_type_check(
        proto_scope,
        (*proto_arg_info).type_0,
        fe_scope,
        (*fe_arg_info).type_0,
    );
}
unsafe extern "C" fn zend_do_perform_implementation_check(
    mut fe: *const zend_function,
    mut fe_scope: *mut zend_class_entry,
    mut proto: *const zend_function,
    mut proto_scope: *mut zend_class_entry,
) -> inheritance_status {
    let mut num_args: uint32_t = 0;
    let mut proto_num_args: uint32_t = 0;
    let mut fe_num_args: uint32_t = 0;
    let mut status: inheritance_status = INHERITANCE_ERROR;
    let mut local_status: inheritance_status = INHERITANCE_ERROR;
    let mut proto_is_variadic: bool = false;
    let mut fe_is_variadic: bool = false;
    if (*proto).common.required_num_args < (*fe).common.required_num_args {
        return INHERITANCE_ERROR;
    }
    if crate::zend_type_core::flags_any_set((*proto).common.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
        && crate::zend_type_core::flags_are_clear((*fe).common.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
    {
        return INHERITANCE_ERROR;
    }
    proto_is_variadic = crate::zend_type_core::flags_any_set((*proto).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t);
    fe_is_variadic = crate::zend_type_core::flags_any_set((*fe).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t);
    if crate::zend_type_core::value_is_nonzero(proto_is_variadic as ::core::ffi::c_int) && !fe_is_variadic {
        return INHERITANCE_ERROR;
    }
    proto_num_args = (*proto)
        .common
        .num_args
        .wrapping_add(proto_is_variadic as uint32_t);
    fe_num_args = (*fe)
        .common
        .num_args
        .wrapping_add(fe_is_variadic as uint32_t);
    num_args = if proto_num_args > fe_num_args {
        proto_num_args
    } else {
        fe_num_args
    };
    status = INHERITANCE_SUCCESS;
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_args {
        let mut proto_arg_info: *mut zend_arg_info = if i < proto_num_args {
            (*proto).common.arg_info.offset(i as isize) as *mut zend_arg_info
        } else if crate::zend_type_core::value_is_nonzero(proto_is_variadic as ::core::ffi::c_int) {
            (*proto)
                .common
                .arg_info
                .offset(proto_num_args.wrapping_sub(1 as uint32_t) as isize)
                as *mut zend_arg_info
        } else {
            ::core::ptr::null_mut::<zend_arg_info>()
        };
        let mut fe_arg_info: *mut zend_arg_info = if i < fe_num_args {
            (*fe).common.arg_info.offset(i as isize) as *mut zend_arg_info
        } else if crate::zend_type_core::value_is_nonzero(fe_is_variadic as ::core::ffi::c_int) {
            (*fe)
                .common
                .arg_info
                .offset(fe_num_args.wrapping_sub(1 as uint32_t) as isize)
                as *mut zend_arg_info
        } else {
            ::core::ptr::null_mut::<zend_arg_info>()
        };
        if crate::zend_type_core::ptr_is_present(proto_arg_info.is_null()) {
            if crate::zend_type_core::ptr_is_absent(fe_arg_info.is_null()) {
                return INHERITANCE_ERROR;
            }
            local_status = zend_do_perform_arg_type_hint_check(
                fe_scope,
                fe_arg_info,
                proto_scope,
                proto_arg_info,
            );
            if (local_status as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (local_status as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return INHERITANCE_ERROR;
                }
                status = INHERITANCE_UNRESOLVED;
            }
            if (*fe_arg_info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t
                != (*proto_arg_info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t
            {
                return INHERITANCE_ERROR;
            }
        }
        i = i.wrapping_add(1);
    }
    if crate::zend_type_core::flags_any_set((*proto).common.fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
        if crate::zend_type_core::flags_are_clear((*fe).common.fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            if !((*(*proto)
                .common
                .arg_info
                .offset(-(1 as ::core::ffi::c_int) as isize))
            .type_0
            .type_mask
                & _ZEND_IS_TENTATIVE_BIT as uint32_t
                != 0 as uint32_t)
            {
                return INHERITANCE_ERROR;
            }
            if status as ::core::ffi::c_int == INHERITANCE_SUCCESS as ::core::ffi::c_int {
                return INHERITANCE_WARNING;
            }
            return status;
        }
        local_status = zend_perform_covariant_type_check(
            fe_scope,
            (*(*fe)
                .common
                .arg_info
                .offset(-(1 as ::core::ffi::c_int) as isize))
            .type_0,
            proto_scope,
            (*(*proto)
                .common
                .arg_info
                .offset(-(1 as ::core::ffi::c_int) as isize))
            .type_0,
        );
        if (local_status as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if local_status as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
                && (*(*proto)
                    .common
                    .arg_info
                    .offset(-(1 as ::core::ffi::c_int) as isize))
                .type_0
                .type_mask
                    & _ZEND_IS_TENTATIVE_BIT as uint32_t
                    != 0 as uint32_t
            {
                local_status = INHERITANCE_WARNING;
            }
            return local_status;
        }
    }
    return status;
}
unsafe extern "C" fn zend_append_type_hint(
    mut str: *mut smart_str,
    mut scope: *mut zend_class_entry,
    mut arg_info: *const zend_arg_info,
    mut return_hint: bool,
) {
    if (*arg_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
        let mut type_str: *mut zend_string =
            zend_type_to_string_resolved((*arg_info).type_0, scope);
        smart_str_append(str, type_str);
        zend_string_release(type_str as *mut zend_string);
        if !return_hint {
            smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn zend_get_function_declaration(
    mut fptr: *const zend_function,
    mut scope: *mut zend_class_entry,
) -> *mut zend_string {
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if crate::zend_type_core::flags_any_set((*fptr).op_array.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t) {
        smart_str_appends(
            &raw mut str,
            b"& \0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::ptr_is_present((*fptr).common.scope.is_null()) {
        if crate::zend_type_core::flags_any_set((*(*fptr).common.scope).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t) {
            smart_str_appends(
                &raw mut str,
                &raw mut (*(*(*fptr).common.scope).name).val as *mut ::core::ffi::c_char,
            );
        } else {
            smart_str_appendl(
                &raw mut str,
                &raw mut (*(*(*fptr).common.scope).name).val as *mut ::core::ffi::c_char,
                (*(*(*fptr).common.scope).name).len,
            );
        }
        smart_str_appends(
            &raw mut str,
            b"::\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    smart_str_append(&raw mut str, (*fptr).common.function_name);
    smart_str_appendc(&raw mut str, '(' as i32 as ::core::ffi::c_char);
    if crate::zend_type_core::ptr_is_present((*fptr).common.arg_info.is_null()) {
        let mut num_args: uint32_t = 0;
        let mut required: uint32_t = 0;
        let mut arg_info: *mut zend_arg_info = (*fptr).common.arg_info;
        required = (*fptr).common.required_num_args;
        num_args = (*fptr).common.num_args;
        if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < num_args {
            zend_append_type_hint(&raw mut str, scope, arg_info, 0 as ::core::ffi::c_int != 0);
            if (*arg_info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t != 0 {
                smart_str_appendc(&raw mut str, '&' as i32 as ::core::ffi::c_char);
            }
            if (*arg_info).type_0.type_mask & _ZEND_IS_VARIADIC_BIT as uint32_t != 0 as uint32_t {
                smart_str_appends(
                    &raw mut str,
                    b"...\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            smart_str_appendc(&raw mut str, '$' as i32 as ::core::ffi::c_char);
            if (*fptr).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
                smart_str_appends(
                    &raw mut str,
                    (*(arg_info as *mut zend_internal_arg_info)).name,
                );
            } else {
                smart_str_appendl(
                    &raw mut str,
                    &raw mut (*(*arg_info).name).val as *mut ::core::ffi::c_char,
                    (*(*arg_info).name).len,
                );
            }
            if i >= required
                && !((*arg_info).type_0.type_mask & _ZEND_IS_VARIADIC_BIT as uint32_t
                    != 0 as uint32_t)
            {
                smart_str_appends(
                    &raw mut str,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                );
                if (*fptr).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
                    if !(*(arg_info as *mut zend_internal_arg_info))
                        .default_value
                        .is_null()
                    {
                        smart_str_appends(
                            &raw mut str,
                            (*(arg_info as *mut zend_internal_arg_info)).default_value,
                        );
                    } else {
                        smart_str_appends(
                            &raw mut str,
                            b"<default>\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                } else {
                    let mut precv: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
                    let mut idx: uint32_t = i;
                    let mut op: *mut zend_op = (*fptr).op_array.opcodes;
                    let mut end: *const zend_op = op.offset((*fptr).op_array.last as isize);
                    idx = idx.wrapping_add(1);
                    while op < end as *mut zend_op {
                        if ((*op).opcode as ::core::ffi::c_int == ZEND_RECV
                            || (*op).opcode as ::core::ffi::c_int == ZEND_RECV_INIT)
                            && (*op).op1.num as zend_ulong == idx as zend_ulong
                        {
                            precv = op;
                        }
                        op = op.offset(1);
                    }
                    if crate::zend_type_core::ptr_is_present(precv.is_null())
                        && (*precv).opcode as ::core::ffi::c_int == ZEND_RECV_INIT
                        && (*precv).op2_type as ::core::ffi::c_int != IS_UNUSED
                    {
                        let mut zv: *mut zval = (precv as *mut ::core::ffi::c_char)
                            .offset((*precv).op2.constant as int32_t as isize)
                            as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_FALSE {
                            smart_str_appends(
                                &raw mut str,
                                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_TRUE {
                            smart_str_appends(
                                &raw mut str,
                                b"true\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_NULL {
                            smart_str_appends(
                                &raw mut str,
                                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
                            smart_str_appendc(&raw mut str, '\'' as i32 as ::core::ffi::c_char);
                            smart_str_appendl(
                                &raw mut str,
                                &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                                if (*(*zv).value.str_0).len < 10 as size_t {
                                    (*(*zv).value.str_0).len
                                } else {
                                    10 as size_t
                                },
                            );
                            if (*(*zv).value.str_0).len > 10 as size_t {
                                smart_str_appends(
                                    &raw mut str,
                                    b"...\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                            smart_str_appendc(&raw mut str, '\'' as i32 as ::core::ffi::c_char);
                        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
                            if zend_hash_num_elements((*zv).value.arr) == 0 as uint32_t {
                                smart_str_appends(
                                    &raw mut str,
                                    b"[]\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            } else {
                                smart_str_appends(
                                    &raw mut str,
                                    b"[...]\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
                            let mut ast: *mut zend_ast = ((*zv).value.ast
                                as *mut ::core::ffi::c_char)
                                .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                                as *mut zend_ast;
                            if (*ast).kind as ::core::ffi::c_int
                                == ZEND_AST_CONSTANT as ::core::ffi::c_int
                            {
                                smart_str_append(&raw mut str, zend_ast_get_constant_name(ast));
                            } else if (*ast).kind as ::core::ffi::c_int
                                == ZEND_AST_CLASS_CONST as ::core::ffi::c_int
                                && (**(&raw mut (*ast).child as *mut *mut zend_ast)
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .kind as ::core::ffi::c_int
                                    == ZEND_AST_ZVAL as ::core::ffi::c_int
                                && zval_get_type(zend_ast_get_zval(
                                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                                        .offset(1 as ::core::ffi::c_int as isize),
                                )) as ::core::ffi::c_int
                                    == IS_STRING
                            {
                                smart_str_append(
                                    &raw mut str,
                                    zend_ast_get_str(
                                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                                            .offset(0 as ::core::ffi::c_int as isize),
                                    ),
                                );
                                smart_str_appends(
                                    &raw mut str,
                                    b"::\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                smart_str_append(
                                    &raw mut str,
                                    zend_ast_get_str(
                                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                                            .offset(1 as ::core::ffi::c_int as isize),
                                    ),
                                );
                            } else {
                                smart_str_appends(
                                    &raw mut str,
                                    b"<expression>\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        } else {
                            let mut tmp_zv_str: *mut zend_string =
                                ::core::ptr::null_mut::<zend_string>();
                            let mut zv_str: *mut zend_string =
                                zval_get_tmp_string(zv as *mut zval, &raw mut tmp_zv_str);
                            smart_str_append(&raw mut str, zv_str);
                            zend_tmp_string_release(tmp_zv_str);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
            if i < num_args {
                smart_str_appends(
                    &raw mut str,
                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            arg_info = arg_info.offset(1);
        }
    }
    smart_str_appendc(&raw mut str, ')' as i32 as ::core::ffi::c_char);
    if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
        smart_str_appends(
            &raw mut str,
            b": \0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_append_type_hint(
            &raw mut str,
            scope,
            (*fptr)
                .common
                .arg_info
                .offset(-(1 as ::core::ffi::c_int as isize)),
            1 as ::core::ffi::c_int != 0,
        );
    }
    smart_str_0(&raw mut str);
    return str.s;
}
#[inline(always)]
unsafe extern "C" fn func_filename(mut fn_0: *const zend_function) -> *mut zend_string {
    return if (*fn_0).common.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        (*fn_0).op_array.filename
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
}
#[inline(always)]
unsafe extern "C" fn func_lineno(mut fn_0: *const zend_function) -> uint32_t {
    return if (*fn_0).common.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        (*fn_0).op_array.line_start
    } else {
        0 as uint32_t
    };
}
unsafe extern "C" fn emit_incompatible_method_error(
    mut child: *const zend_function,
    mut child_scope: *mut zend_class_entry,
    mut parent: *const zend_function,
    mut parent_scope: *mut zend_class_entry,
    mut status: inheritance_status,
) {
    let mut parent_prototype: *mut zend_string =
        zend_get_function_declaration(parent, parent_scope);
    let mut child_prototype: *mut zend_string = zend_get_function_declaration(child, child_scope);
    if status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int {
        let mut unresolved_class: *const zend_string = ::core::ptr::null::<zend_string>();
        let mut __ht: *const HashTable = compiler_globals.delayed_autoloads;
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
            if (crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                _p = _p.offset(1);
            } else {
                unresolved_class = (*_p).key;
                break;
            }
        }
        zend_error_at(
            E_COMPILE_ERROR,
            func_filename(child),
            func_lineno(child),
            b"Could not check compatibility between %s and %s, because class %s is not available\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*child_prototype).val as *mut ::core::ffi::c_char,
            &raw mut (*parent_prototype).val as *mut ::core::ffi::c_char,
            &raw const (*unresolved_class).val as *const ::core::ffi::c_char,
        );
    } else if status as ::core::ffi::c_int == INHERITANCE_WARNING as ::core::ffi::c_int {
        let mut return_type_will_change_attribute: *const zend_attribute = zend_get_attribute_str(
            (*child).common.attributes,
            b"returntypewillchange\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if crate::zend_type_core::ptr_is_absent(return_type_will_change_attribute.is_null()) {
            zend_error_at(
                E_DEPRECATED,
                func_filename(child),
                func_lineno(child),
                b"Return type of %s should either be compatible with %s, or the #[\\ReturnTypeWillChange] attribute should be used to temporarily suppress the notice\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*child_prototype).val as *mut ::core::ffi::c_char,
                &raw mut (*parent_prototype).val as *mut ::core::ffi::c_char,
            );
        }
    } else {
        zend_error_at(
            E_COMPILE_ERROR,
            func_filename(child),
            func_lineno(child),
            b"Declaration of %s must be compatible with %s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*child_prototype).val as *mut ::core::ffi::c_char,
            &raw mut (*parent_prototype).val as *mut ::core::ffi::c_char,
        );
    }
    zend_string_efree(child_prototype as *mut zend_string);
    zend_string_efree(parent_prototype as *mut zend_string);
}
unsafe extern "C" fn perform_delayable_implementation_check(
    mut ce: *mut zend_class_entry,
    mut fe: *const zend_function,
    mut fe_scope: *mut zend_class_entry,
    mut proto: *const zend_function,
    mut proto_scope: *mut zend_class_entry,
) {
    let mut status: inheritance_status =
        zend_do_perform_implementation_check(fe, fe_scope, proto, proto_scope);
    if (status as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            add_compatibility_obligation(ce, fe, fe_scope, proto, proto_scope);
        } else {
            emit_incompatible_method_error(fe, fe_scope, proto, proto_scope, status);
        }
    }
}
pub const ZEND_INHERITANCE_LAZY_CHILD_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_CHECK_SILENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_CHECK_PROTO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_CHECK_VISIBILITY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_SET_CHILD_CHANGED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_SET_CHILD_PROTO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_INHERITANCE_RESET_CHILD_OVERRIDE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
unsafe extern "C" fn do_inheritance_check_on_method(
    mut child: *mut zend_function,
    mut child_scope: *mut zend_class_entry,
    mut parent: *mut zend_function,
    mut parent_scope: *mut zend_class_entry,
    mut ce: *mut zend_class_entry,
    mut child_zv: *mut zval,
    mut flags: uint32_t,
) -> inheritance_status {
    let mut child_flags: uint32_t = 0;
    let mut parent_flags: uint32_t = (*parent).common.fn_flags;
    let mut proto: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if (parent_flags
        & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int) as uint32_t
        == ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_SET_CHILD_CHANGED as uint32_t) {
            if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t)
                && child_scope != ce
                && crate::zend_type_core::flags_are_clear((*child_scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
                && (*child).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
            {
                let mut new_function: *mut zend_function = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                ) as *mut zend_function;
                memcpy(
                    new_function as *mut ::core::ffi::c_void,
                    child as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                );
                child = new_function;
                (*child_zv).value.ptr = child as *mut ::core::ffi::c_void;
                flags &= !ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t;
            }
            (*child).common.fn_flags |= ZEND_ACC_CHANGED as uint32_t;
        }
        return INHERITANCE_SUCCESS;
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_PROTO as uint32_t)
        && (parent_flags & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_SILENT as uint32_t) {
            return INHERITANCE_ERROR;
        }
        zend_error_at_noreturn(
            E_COMPILE_ERROR,
            func_filename(child),
            func_lineno(child),
            b"Cannot override final method %s::%s()\0" as *const u8 as *const ::core::ffi::c_char,
            if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::ptr_is_present((*parent).common.scope.is_null()) {
                &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            &raw mut (*(*child).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
    child_flags = (*child).common.fn_flags;
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_PROTO as uint32_t)
        && (child_flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t
            != parent_flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_SILENT as uint32_t) {
            return INHERITANCE_ERROR;
        }
        if crate::zend_type_core::flags_any_set(child_flags, ZEND_ACC_STATIC as uint32_t) {
            zend_error_at_noreturn(
                E_COMPILE_ERROR,
                func_filename(child),
                func_lineno(child),
                b"Cannot make non static method %s::%s() static in class %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::ptr_is_present((*parent).common.scope.is_null()) {
                    &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*(*child).common.function_name).val as *mut ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present(child.is_null()) && crate::zend_type_core::ptr_is_present((*child).common.scope.is_null()) {
                    &raw mut (*(*(*child).common.scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else {
            zend_error_at_noreturn(
                E_COMPILE_ERROR,
                func_filename(child),
                func_lineno(child),
                b"Cannot make static method %s::%s() non static in class %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::ptr_is_present((*parent).common.scope.is_null()) {
                    &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*(*child).common.function_name).val as *mut ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present(child.is_null()) && crate::zend_type_core::ptr_is_present((*child).common.scope.is_null()) {
                    &raw mut (*(*(*child).common.scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_PROTO as uint32_t)
        && (child_flags & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            > parent_flags & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_SILENT as uint32_t) {
            return INHERITANCE_ERROR;
        }
        zend_error_at_noreturn(
            E_COMPILE_ERROR,
            func_filename(child),
            func_lineno(child),
            b"Cannot make non abstract method %s::%s() abstract in class %s\0" as *const u8
                as *const ::core::ffi::c_char,
            if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::ptr_is_present((*parent).common.scope.is_null()) {
                &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            &raw mut (*(*child).common.function_name).val as *mut ::core::ffi::c_char,
            if crate::zend_type_core::ptr_is_present(child.is_null()) && crate::zend_type_core::ptr_is_present((*child).common.scope.is_null()) {
                &raw mut (*(*(*child).common.scope).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_SET_CHILD_CHANGED as uint32_t)
        && parent_flags & (ZEND_ACC_PRIVATE | ZEND_ACC_CHANGED) as uint32_t != 0
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t)
            && child_scope != ce
            && crate::zend_type_core::flags_are_clear((*child_scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
            && (*child).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        {
            let mut new_function_0: *mut zend_function = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            ) as *mut zend_function;
            memcpy(
                new_function_0 as *mut ::core::ffi::c_void,
                child as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
            child = new_function_0;
            (*child_zv).value.ptr = child as *mut ::core::ffi::c_void;
            flags &= !ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t;
        }
        (*child).common.fn_flags |= ZEND_ACC_CHANGED as uint32_t;
    }
    proto = if crate::zend_type_core::ptr_is_present((*parent).common.prototype.is_null()) {
        (*parent).common.prototype
    } else {
        parent
    };
    if crate::zend_type_core::flags_any_set(parent_flags, ZEND_ACC_CTOR as uint32_t) {
        if crate::zend_type_core::flags_are_clear((*proto).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
            return INHERITANCE_SUCCESS;
        }
        parent = proto;
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_SET_CHILD_PROTO as uint32_t)
        && (*child).common.prototype != proto
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t)
            && child_scope != ce
            && crate::zend_type_core::flags_are_clear((*child_scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
            && (*child).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        {
            let mut new_function_1: *mut zend_function = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            ) as *mut zend_function;
            memcpy(
                new_function_1 as *mut ::core::ffi::c_void,
                child as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
            child = new_function_1;
            (*child_zv).value.ptr = child as *mut ::core::ffi::c_void;
            flags &= !ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t;
        }
        (*child).common.prototype = proto;
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_VISIBILITY as uint32_t)
        && child_flags & ZEND_ACC_PPP_MASK as uint32_t
            > parent_flags & ZEND_ACC_PPP_MASK as uint32_t
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_SILENT as uint32_t) {
            return INHERITANCE_ERROR;
        }
        zend_error_at_noreturn(
            E_COMPILE_ERROR,
            func_filename(child),
            func_lineno(child),
            b"Access level to %s::%s() must be %s (as in class %s)%s\0" as *const u8
                as *const ::core::ffi::c_char,
            if crate::zend_type_core::ptr_is_present(child.is_null()) && crate::zend_type_core::ptr_is_present((*child).common.scope.is_null()) {
                &raw mut (*(*(*child).common.scope).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            &raw mut (*(*child).common.function_name).val as *mut ::core::ffi::c_char,
            zend_visibility_string(parent_flags),
            if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::ptr_is_present((*parent).common.scope.is_null()) {
                &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if crate::zend_type_core::flags_any_set(parent_flags, ZEND_ACC_PUBLIC as uint32_t) {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b" or weaker\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_PROTO as uint32_t) {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_CHECK_SILENT as uint32_t) {
            return zend_do_perform_implementation_check(child, child_scope, parent, parent_scope);
        }
        perform_delayable_implementation_check(ce, child, child_scope, parent, parent_scope);
    }
    if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_RESET_CHILD_OVERRIDE as uint32_t)
        && crate::zend_type_core::flags_any_set((*child).common.fn_flags, ZEND_ACC_OVERRIDE as uint32_t)
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t)
            && child_scope != ce
            && crate::zend_type_core::flags_are_clear((*child_scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
            && (*child).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        {
            let mut new_function_2: *mut zend_function = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            ) as *mut zend_function;
            memcpy(
                new_function_2 as *mut ::core::ffi::c_void,
                child as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
            child = new_function_2;
            (*child_zv).value.ptr = child as *mut ::core::ffi::c_void;
            flags &= !ZEND_INHERITANCE_LAZY_CHILD_CLONE as uint32_t;
        }
        (*child).common.fn_flags &= !ZEND_ACC_OVERRIDE as uint32_t;
    }
    return INHERITANCE_SUCCESS;
}
unsafe extern "C" fn do_inherit_method(
    mut key: *mut zend_string,
    mut parent: *mut zend_function,
    mut ce: *mut zend_class_entry,
    mut is_interface: bool,
    mut flags: uint32_t,
) {
    let mut child: *mut zval =
        zend_hash_find_known_hash(&raw mut (*ce).function_table, key) as *mut zval;
    if crate::zend_type_core::ptr_is_present(child.is_null()) {
        let mut func: *mut zend_function = (*child).value.ptr as *mut zend_function;
        if crate::zend_type_core::value_is_nonzero(is_interface as ::core::ffi::c_int)
            && (func == parent) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return;
        }
        do_inheritance_check_on_method(
            func,
            (*func).common.scope,
            parent,
            (*parent).common.scope,
            ce,
            child,
            flags,
        );
    } else {
        if crate::zend_type_core::value_is_nonzero(is_interface as ::core::ffi::c_int)
            || (*parent).common.fn_flags
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                != 0
        {
            (*ce).ce_flags |= ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
        }
        parent = zend_duplicate_function(parent, ce);
        if !is_interface {
            _zend_hash_append_ptr(
                &raw mut (*ce).function_table,
                key as *mut zend_string,
                parent as *mut ::core::ffi::c_void,
            );
        } else {
            zend_hash_add_new_ptr(
                &raw mut (*ce).function_table,
                key as *mut zend_string,
                parent as *mut ::core::ffi::c_void,
            );
        }
    };
}
unsafe extern "C" fn full_property_types_compatible(
    mut parent_info: *const zend_property_info,
    mut child_info: *const zend_property_info,
    mut variance: prop_variance,
) -> inheritance_status {
    if (*parent_info).type_0.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t
        == (*child_info).type_0.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t
        && (*parent_info).type_0.ptr as *mut zend_string
            == (*child_info).type_0.ptr as *mut zend_string
    {
        return INHERITANCE_SUCCESS;
    }
    if ((*parent_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
        as ::core::ffi::c_int
        != ((*child_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
            as ::core::ffi::c_int
    {
        return INHERITANCE_ERROR;
    }
    let mut status1: inheritance_status = (if variance as ::core::ffi::c_uint
        == PROP_CONTRAVARIANT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        INHERITANCE_SUCCESS as ::core::ffi::c_int
    } else {
        zend_perform_covariant_type_check(
            (*child_info).ce,
            (*child_info).type_0,
            (*parent_info).ce,
            (*parent_info).type_0,
        ) as ::core::ffi::c_int
    }) as inheritance_status;
    let mut status2: inheritance_status = (if variance as ::core::ffi::c_uint
        == PROP_COVARIANT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        INHERITANCE_SUCCESS as ::core::ffi::c_int
    } else {
        zend_perform_covariant_type_check(
            (*parent_info).ce,
            (*parent_info).type_0,
            (*child_info).ce,
            (*child_info).type_0,
        ) as ::core::ffi::c_int
    }) as inheritance_status;
    if status1 as ::core::ffi::c_int == INHERITANCE_SUCCESS as ::core::ffi::c_int
        && status2 as ::core::ffi::c_int == INHERITANCE_SUCCESS as ::core::ffi::c_int
    {
        return INHERITANCE_SUCCESS;
    }
    if status1 as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
        || status2 as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
    {
        return INHERITANCE_ERROR;
    }
    return INHERITANCE_UNRESOLVED;
}
unsafe extern "C" fn emit_incompatible_property_error(
    mut child: *const zend_property_info,
    mut parent: *const zend_property_info,
    mut variance: prop_variance,
) {
    let mut type_str: *mut zend_string =
        zend_type_to_string_resolved((*parent).type_0, (*parent).ce);
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Type of %s::$%s must be %s%s (as in class %s)\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*child).ce).name).val as *mut ::core::ffi::c_char,
        zend_get_unmangled_property_name((*child).name),
        if variance as ::core::ffi::c_uint
            == PROP_INVARIANT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else if variance as ::core::ffi::c_uint
            == PROP_COVARIANT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            b"subtype of \0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"supertype of \0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut (*type_str).val as *mut ::core::ffi::c_char,
        &raw mut (*(*(*parent).ce).name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn emit_set_hook_type_error(
    mut child: *const zend_property_info,
    mut parent: *const zend_property_info,
) {
    let mut set_type: zend_type = (*(**(*parent)
        .hooks
        .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
    .common
    .arg_info
    .offset(0 as ::core::ffi::c_int as isize))
    .type_0;
    let mut type_str: *mut zend_string = zend_type_to_string_resolved(set_type, (*parent).ce);
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Set type of %s::$%s must be supertype of %s (as in %s %s)\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*child).ce).name).val as *mut ::core::ffi::c_char,
        zend_get_unmangled_property_name((*child).name),
        &raw mut (*type_str).val as *mut ::core::ffi::c_char,
        zend_get_object_type_case((*parent).ce, false_0 != 0),
        &raw mut (*(*(*parent).ce).name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn verify_property_type_compatibility(
    mut parent_info: *const zend_property_info,
    mut child_info: *const zend_property_info,
    mut variance: prop_variance,
    mut throw_on_error: bool,
    mut throw_on_unresolved: bool,
) -> inheritance_status {
    let mut result: inheritance_status =
        full_property_types_compatible(parent_info, child_info, variance);
    if result as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
        && crate::zend_type_core::value_is_nonzero(throw_on_error as ::core::ffi::c_int)
        || result as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int
            && crate::zend_type_core::value_is_nonzero(throw_on_unresolved as ::core::ffi::c_int)
    {
        emit_incompatible_property_error(child_info, parent_info, variance);
    }
    if result as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int {
        return result;
    }
    if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_ABSTRACT as uint32_t) {
        if !(*(*parent_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
        .is_null()
            && (crate::zend_type_core::ptr_is_absent((*child_info).hooks.is_null())
                || (*(*child_info)
                    .hooks
                    .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
                .is_null())
        {
            let mut set_type: zend_type = (*(**(*parent_info)
                .hooks
                .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
            .common
            .arg_info
            .offset(0 as ::core::ffi::c_int as isize))
            .type_0;
            let mut result_0: inheritance_status = zend_perform_covariant_type_check(
                (*parent_info).ce,
                set_type,
                (*child_info).ce,
                (*child_info).type_0,
            );
            if result_0 as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
                && crate::zend_type_core::value_is_nonzero(throw_on_error as ::core::ffi::c_int)
                || result_0 as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int
                    && crate::zend_type_core::value_is_nonzero(throw_on_unresolved as ::core::ffi::c_int)
            {
                emit_set_hook_type_error(child_info, parent_info);
            }
        }
    }
    return INHERITANCE_SUCCESS;
}
unsafe extern "C" fn property_has_operation(
    mut prop_info: *const zend_property_info,
    mut kind: zend_property_hook_kind,
) -> bool {
    return crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
        && (kind as ::core::ffi::c_uint
            == ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as ::core::ffi::c_uint
            || crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_READONLY as uint32_t))
        || crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) && !(*(*prop_info).hooks.offset(kind as isize)).is_null();
}
unsafe extern "C" fn inherit_property_hook(
    mut ce: *mut zend_class_entry,
    mut parent_info: *mut zend_property_info,
    mut child_info: *mut zend_property_info,
    mut kind: zend_property_hook_kind,
) {
    let mut parent: *mut zend_function = if crate::zend_type_core::ptr_is_present((*parent_info).hooks.is_null()) {
        *(*parent_info).hooks.offset(kind as isize)
    } else {
        ::core::ptr::null_mut::<zend_function>()
    };
    let mut child: *mut zend_function = if crate::zend_type_core::ptr_is_present((*child_info).hooks.is_null()) {
        *(*child_info).hooks.offset(kind as isize)
    } else {
        ::core::ptr::null_mut::<zend_function>()
    };
    if crate::zend_type_core::ptr_is_present(child.is_null())
        && crate::zend_type_core::flags_any_set((*child).common.fn_flags, ZEND_ACC_OVERRIDE as uint32_t)
        && crate::zend_type_core::value_is_nonzero(property_has_operation(parent_info, kind) as ::core::ffi::c_int)
    {
        (*child).common.fn_flags &= !ZEND_ACC_OVERRIDE as uint32_t;
    }
    if crate::zend_type_core::ptr_is_absent(parent.is_null()) {
        return;
    }
    if crate::zend_type_core::ptr_is_absent(child.is_null()) {
        if crate::zend_type_core::flags_any_set((*parent).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
            if property_has_operation(child_info, kind) {
                return;
            }
            (*ce).ce_flags |= ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
        }
        if crate::zend_type_core::ptr_is_absent((*child_info).hooks.is_null()) {
            (*ce).num_hooked_props = (*ce).num_hooked_props.wrapping_add(1);
            (*child_info).hooks = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ZEND_PROPERTY_HOOK_STRUCT_SIZE,
            ) as *mut *mut zend_function;
            memset(
                (*child_info).hooks as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ZEND_PROPERTY_HOOK_STRUCT_SIZE,
            );
        }
        let ref mut fresh7 = *(*child_info).hooks.offset(kind as isize);
        *fresh7 = zend_duplicate_function(parent, ce);
        return;
    }
    (*child).common.prototype = if crate::zend_type_core::ptr_is_present((*parent).common.prototype.is_null()) {
        (*parent).common.prototype
    } else {
        parent
    };
    let mut parent_flags: uint32_t = (*parent).common.fn_flags;
    if crate::zend_type_core::flags_any_set(parent_flags, ZEND_ACC_PRIVATE as uint32_t) {
        (*child).common.fn_flags |= ZEND_ACC_CHANGED as uint32_t;
        return;
    }
    if crate::zend_type_core::flags_any_set(parent_flags, ZEND_ACC_FINAL as uint32_t) {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"Cannot override final property hook %s::%s()\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*parent).common.scope).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*parent).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
    do_inheritance_check_on_method(
        child,
        (*child).common.scope,
        parent,
        (*parent).common.scope,
        ce,
        ::core::ptr::null_mut::<zval>(),
        (ZEND_INHERITANCE_CHECK_PROTO
            | ZEND_INHERITANCE_CHECK_VISIBILITY
            | ZEND_INHERITANCE_SET_CHILD_CHANGED
            | ZEND_INHERITANCE_SET_CHILD_PROTO
            | ZEND_INHERITANCE_RESET_CHILD_OVERRIDE) as uint32_t,
    );
}
unsafe extern "C" fn prop_get_variance(mut prop_info: *const zend_property_info) -> prop_variance {
    let mut unbacked: bool = crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t);
    if crate::zend_type_core::value_is_nonzero(unbacked as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) {
        if (*(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
        .is_null()
        {
            return PROP_COVARIANT;
        }
        if (*(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize))
        .is_null()
        {
            return PROP_CONTRAVARIANT;
        }
    }
    return PROP_INVARIANT;
}
unsafe extern "C" fn do_inherit_property(
    mut parent_info: *mut zend_property_info,
    mut key: *mut zend_string,
    mut ce: *mut zend_class_entry,
) {
    let mut child: *mut zval =
        zend_hash_find_known_hash(&raw mut (*ce).properties_info, key) as *mut zval;
    if crate::zend_type_core::ptr_is_present(child.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut child_info: *mut zend_property_info = (*child).value.ptr as *mut zend_property_info;
        if (*parent_info).flags & (ZEND_ACC_PRIVATE | ZEND_ACC_CHANGED) as uint32_t != 0 {
            (*child_info).flags |= ZEND_ACC_CHANGED as uint32_t;
        }
        if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_FINAL as uint32_t) {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Cannot override final property %s::$%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*key).val as *mut ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_are_clear((*parent_info).flags, ZEND_ACC_PRIVATE as uint32_t) {
            if crate::zend_type_core::flags_are_clear((*(*parent_info).ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
                (*child_info).prototype = (*parent_info).prototype;
            }
            if ((*parent_info).flags
                & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t
                != (*child_info).flags
                    & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Cannot redeclare %s%s::$%s as %s%s::$%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_STATIC as uint32_t) {
                        b"static \0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"non static \0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    if crate::zend_type_core::flags_any_set((*child_info).flags, ZEND_ACC_STATIC as uint32_t) {
                        b"static \0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"non static \0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                );
            }
            if ((*child_info).flags
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != (*parent_info).flags
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if crate::zend_type_core::flags_are_clear((*parent_info).flags, ZEND_ACC_ABSTRACT as uint32_t) {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Cannot redeclare %s property %s::$%s as %s %s::$%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_READONLY as uint32_t) {
                            b"readonly\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"non-readonly\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        if crate::zend_type_core::flags_any_set((*child_info).flags, ZEND_ACC_READONLY as uint32_t) {
                            b"readonly\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"non-readonly\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                }
            }
            if ((*child_info).flags
                & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int)
                    as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
                && !(crate::zend_type_core::ptr_is_present((*parent_info).hooks.is_null())
                    && crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
                    && (*(*parent_info)
                        .hooks
                        .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
                    .is_null())
            {
                let mut parent_set_visibility: uint32_t =
                    (*parent_info).flags & ZEND_ACC_PPP_SET_MASK as uint32_t;
                if crate::zend_type_core::value_is_zero(parent_set_visibility) {
                    parent_set_visibility = zend_visibility_to_set_visibility(
                        (*parent_info).flags & ZEND_ACC_PPP_MASK as uint32_t,
                    );
                }
                let mut child_set_visibility: uint32_t =
                    (*child_info).flags & ZEND_ACC_PPP_SET_MASK as uint32_t;
                if child_set_visibility > parent_set_visibility {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Set access level of %s::$%s must be %s (as in class %s)%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                        zend_asymmetric_visibility_string((*parent_info).flags),
                        &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                        if crate::zend_type_core::flags_are_clear((*parent_info).flags, ZEND_ACC_PPP_SET_MASK as uint32_t) {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b" or weaker\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                }
            }
            if ((*child_info).flags
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t
                > (*parent_info).flags
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Access level to %s::$%s must be %s (as in class %s)%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    zend_visibility_string((*parent_info).flags),
                    &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                    if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_PUBLIC as uint32_t) {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b" or weaker\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            if crate::zend_type_core::flags_are_clear((*child_info).flags, ZEND_ACC_STATIC as uint32_t)
                && crate::zend_type_core::flags_are_clear((*parent_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
            {
                let mut use_child_prop: bool =
                    crate::zend_type_core::ptr_is_absent((*parent_info).hooks.is_null()) && crate::zend_type_core::ptr_is_present((*child_info).hooks.is_null());
                if crate::zend_type_core::value_is_nonzero(use_child_prop as ::core::ffi::c_int)
                    && (*child_info).offset == ZEND_VIRTUAL_PROPERTY_OFFSET
                {
                    (*child_info).offset = (40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*ce).default_properties_count as usize),
                    ) as uint32_t;
                    (*ce).default_properties_count += 1;
                    (*ce).default_properties_table =
                        (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                            __zend_realloc(
                                (*ce).default_properties_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        } else {
                            _erealloc(
                                (*ce).default_properties_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        }) as *mut zval;
                    let mut property_default_ptr: *mut zval = (*ce).default_properties_table.offset(
                        ((*child_info)
                            .offset
                            .wrapping_sub((40 as usize).wrapping_add(
                                (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                            ) as uint32_t) as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as isize,
                    ) as *mut zval;
                    (*property_default_ptr).u1.type_info = IS_UNDEF as uint32_t;
                    (*property_default_ptr).u2.extra = IS_PROP_UNINIT as uint32_t;
                }
                let mut parent_num: ::core::ffi::c_int =
                    ((*parent_info)
                        .offset
                        .wrapping_sub((40 as usize).wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                        ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as ::core::ffi::c_int;
                zval_ptr_dtor_nogc(
                    (*ce).default_properties_table.offset(parent_num as isize) as *mut zval
                );
                if (*child_info).offset != ZEND_VIRTUAL_PROPERTY_OFFSET {
                    if use_child_prop {
                        (*(*ce).default_properties_table.offset(parent_num as isize))
                            .u1
                            .type_info = IS_UNDEF as uint32_t;
                    } else {
                        let mut child_num: ::core::ffi::c_int =
                            ((*child_info)
                                .offset
                                .wrapping_sub(
                                    (40 as usize).wrapping_add(
                                        (::core::mem::size_of::<zval>() as usize)
                                            .wrapping_mul(0 as usize),
                                    ) as uint32_t,
                                ) as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                as ::core::ffi::c_int;
                        *(*ce).default_properties_table.offset(parent_num as isize) =
                            *(*ce).default_properties_table.offset(child_num as isize);
                        (*(*ce).default_properties_table.offset(child_num as isize))
                            .u1
                            .type_info = IS_UNDEF as uint32_t;
                    }
                } else if (*child_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                    != 0 as uint32_t
                {
                    (*(*ce).default_properties_table.offset(parent_num as isize))
                        .u1
                        .type_info = IS_UNDEF as uint32_t;
                } else {
                    (*(*ce).default_properties_table.offset(parent_num as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                }
                if !use_child_prop {
                    (*child_info).offset = (*parent_info).offset;
                }
                (*child_info).flags &= !ZEND_ACC_VIRTUAL as uint32_t;
            }
            if crate::zend_type_core::ptr_is_present((*parent_info).hooks.is_null()) || crate::zend_type_core::ptr_is_present((*child_info).hooks.is_null()) {
                let mut i: uint32_t = 0 as uint32_t;
                while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                    inherit_property_hook(
                        ce,
                        parent_info,
                        child_info,
                        i as zend_property_hook_kind,
                    );
                    i = i.wrapping_add(1);
                }
            }
            let mut variance: prop_variance = prop_get_variance(parent_info);
            if (*parent_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                let mut status: inheritance_status = verify_property_type_compatibility(
                    parent_info,
                    child_info,
                    variance,
                    true_0 != 0,
                    false_0 != 0,
                );
                if status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int {
                    add_property_compatibility_obligation(ce, child_info, parent_info, variance);
                }
            } else if ((*child_info).type_0.type_mask
                & ((1 as uint32_t) << 25 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
                != 0 as uint32_t
                && !((*parent_info).type_0.type_mask
                    & ((1 as uint32_t) << 25 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
                    != 0 as uint32_t)) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Type of %s::$%s must be omitted to match the parent definition in class %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*(*parent_info).ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            if (*child_info).ce == ce {
                (*child_info).flags &= !ZEND_ACC_OVERRIDE as uint32_t;
            }
        }
    } else {
        let mut hooks: *mut *mut zend_function = (*parent_info).hooks;
        if crate::zend_type_core::ptr_is_present(hooks.is_null()) {
            (*ce).num_hooked_props = (*ce).num_hooked_props.wrapping_add(1);
            if crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_ABSTRACT as uint32_t) {
                (*ce).ce_flags |= ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
            }
        }
        _zend_hash_append_ptr(
            &raw mut (*ce).properties_info,
            key as *mut zend_string,
            parent_info as *mut ::core::ffi::c_void,
        );
    };
}
#[inline]
unsafe extern "C" fn do_implement_interface(
    mut ce: *mut zend_class_entry,
    mut iface: *mut zend_class_entry,
) {
    if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t)
        && (*iface)
            .c2rust_unnamed_0
            .interface_gets_implemented
            .is_some()
        && (*iface)
            .c2rust_unnamed_0
            .interface_gets_implemented
            .expect("non-null function pointer")(
            iface as *mut zend_class_entry,
            ce as *mut zend_class_entry,
        ) == FAILURE as ::core::ffi::c_int
    {
        zend_error_noreturn(
            E_CORE_ERROR,
            b"%s %s could not implement interface %s\0" as *const u8 as *const ::core::ffi::c_char,
            zend_get_object_type_uc(ce),
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*iface).name).val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_do_inherit_interfaces(
    mut ce: *mut zend_class_entry,
    mut iface: *const zend_class_entry,
) {
    let mut i: uint32_t = 0;
    let mut ce_num: uint32_t = 0;
    let mut if_num: uint32_t = (*iface).num_interfaces;
    ce_num = (*ce).num_interfaces;
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        (*ce).c2rust_unnamed_1.interfaces = realloc(
            (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                .wrapping_mul(ce_num.wrapping_add(if_num) as size_t),
        ) as *mut *mut zend_class_entry
            as *mut *mut zend_class_entry;
    } else {
        (*ce).c2rust_unnamed_1.interfaces = _erealloc(
            (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                .wrapping_mul(ce_num.wrapping_add(if_num) as size_t),
        ) as *mut *mut zend_class_entry
            as *mut *mut zend_class_entry;
    }
    loop {
        let fresh3 = if_num;
        if_num = if_num.wrapping_sub(1);
        if !(crate::zend_type_core::value_is_nonzero(fresh3)) {
            break;
        }
        let mut entry: *mut zend_class_entry =
            *(*iface).c2rust_unnamed_1.interfaces.offset(if_num as isize) as *mut zend_class_entry;
        i = 0 as uint32_t;
        while i < ce_num {
            if *(*ce).c2rust_unnamed_1.interfaces.offset(i as isize) == entry {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == ce_num {
            let fresh4 = (*ce).num_interfaces;
            (*ce).num_interfaces = (*ce).num_interfaces.wrapping_add(1);
            let ref mut fresh5 = *(*ce).c2rust_unnamed_1.interfaces.offset(fresh4 as isize);
            *fresh5 = entry as *mut zend_class_entry;
        }
    }
    (*ce).ce_flags |= ZEND_ACC_RESOLVED_INTERFACES as uint32_t;
    while ce_num < (*ce).num_interfaces {
        let fresh6 = ce_num;
        ce_num = ce_num.wrapping_add(1);
        do_implement_interface(
            ce,
            *(*ce).c2rust_unnamed_1.interfaces.offset(fresh6 as isize) as *mut zend_class_entry,
        );
    }
}
unsafe extern "C" fn emit_incompatible_class_constant_error(
    mut child: *const zend_class_constant,
    mut parent: *const zend_class_constant,
    mut const_name: *const zend_string,
) {
    let mut type_str: *mut zend_string =
        zend_type_to_string_resolved((*parent).type_0, (*parent).ce);
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Type of %s::%s must be compatible with %s::%s of type %s\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*child).ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*const_name).val as *const ::core::ffi::c_char,
        &raw mut (*(*(*parent).ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*const_name).val as *const ::core::ffi::c_char,
        &raw mut (*type_str).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn class_constant_types_compatible(
    mut parent: *const zend_class_constant,
    mut child: *const zend_class_constant,
) -> inheritance_status {
    if !((*child).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
        return INHERITANCE_ERROR;
    }
    return zend_perform_covariant_type_check(
        (*child).ce,
        (*child).type_0,
        (*parent).ce,
        (*parent).type_0,
    );
}
unsafe extern "C" fn do_inherit_class_constant(
    mut name: *mut zend_string,
    mut parent_const: *mut zend_class_constant,
    mut ce: *mut zend_class_entry,
) {
    let mut zv: *mut zval =
        zend_hash_find_known_hash(&raw mut (*ce).constants_table, name) as *mut zval;
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        c = (*zv).value.ptr as *mut zend_class_constant;
        let mut inherit: bool = do_inherit_constant_check(ce, parent_const, name);
    } else if crate::zend_type_core::flags_are_clear((*parent_const).value.u2.constant_flags, ZEND_ACC_PRIVATE as uint32_t) {
        if zval_get_type(&raw mut (*parent_const).value) as ::core::ffi::c_int == IS_CONSTANT_AST {
            (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
            (*ce).ce_flags |= ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
            if crate::zend_type_core::flags_any_set((*(*ce).c2rust_unnamed.parent).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
                c = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    ::core::mem::size_of::<zend_class_constant>() as size_t,
                ) as *mut zend_class_constant;
                memcpy(
                    c as *mut ::core::ffi::c_void,
                    parent_const as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_class_constant>() as size_t,
                );
                parent_const = c;
                (*c).value.u2.constant_flags |= CONST_OWNED as uint32_t;
            }
        }
        if crate::zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS) {
            c = (if 1 as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<zend_class_constant>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<zend_class_constant>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_class_constant>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_class_constant>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_class_constant>() as size_t)
            }) as *mut zend_class_constant;
            memcpy(
                c as *mut ::core::ffi::c_void,
                parent_const as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_class_constant>() as size_t,
            );
            parent_const = c;
        }
        _zend_hash_append_ptr(
            &raw mut (*ce).constants_table,
            name as *mut zend_string,
            parent_const as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_properties_info_table(mut ce: *mut zend_class_entry) {
    let mut table: *mut *mut zend_property_info =
        ::core::ptr::null_mut::<*mut zend_property_info>();
    let mut prop: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut size: size_t = 0;
    if (*ce).default_properties_count == 0 as ::core::ffi::c_int {
        return;
    }
    size = (::core::mem::size_of::<*mut zend_property_info>() as usize)
        .wrapping_mul((*ce).default_properties_count as usize) as size_t;
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        table =
            zend_arena_alloc(&raw mut compiler_globals.arena, size) as *mut *mut zend_property_info;
        (*ce).properties_info_table = table as *mut *mut _zend_property_info;
    } else {
        table = (if 1 as ::core::ffi::c_int != 0 {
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
        }) as *mut *mut zend_property_info;
        (*ce).properties_info_table = table as *mut *mut _zend_property_info;
    }
    memset(
        table as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        size,
    );
    if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null())
        && (*(*ce).c2rust_unnamed.parent).default_properties_count != 0 as ::core::ffi::c_int
    {
        let mut parent_table: *mut *mut zend_property_info =
            (*(*ce).c2rust_unnamed.parent).properties_info_table as *mut *mut zend_property_info;
        memcpy(
            table as *mut ::core::ffi::c_void,
            parent_table as *const ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_property_info>() as size_t)
                .wrapping_mul((*(*ce).c2rust_unnamed.parent).default_properties_count as size_t),
        );
        if (*ce).default_properties_count == (*(*ce).c2rust_unnamed.parent).default_properties_count
        {
            return;
        }
    }
    let mut __ht: *const HashTable = &raw mut (*ce).properties_info;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            let mut key: *mut zend_string = (*_p).key as *mut zend_string;
            prop = (*_z).value.ptr as *mut zend_property_info;
            if (*prop).ce == ce
                && crate::zend_type_core::flags_are_clear((*prop).flags, ZEND_ACC_STATIC as uint32_t)
                && crate::zend_type_core::flags_are_clear((*prop).flags, ZEND_ACC_VIRTUAL as uint32_t)
            {
                let mut root_prop: *const zend_property_info =
                    (*prop).prototype as *const zend_property_info;
                if ((*root_prop).flags
                    & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    root_prop = prop;
                    let mut parent_ce: *mut zend_class_entry =
                        ::core::ptr::null_mut::<zend_class_entry>();
                    loop {
                        parent_ce =
                            (*(*root_prop).ce).c2rust_unnamed.parent as *mut zend_class_entry;
                        if crate::zend_type_core::ptr_is_absent(parent_ce.is_null()) {
                            break;
                        }
                        let mut parent_prop: *mut zend_property_info = zend_hash_find_ptr(
                            &raw mut (*parent_ce).properties_info,
                            key as *mut zend_string,
                        )
                            as *mut zend_property_info;
                        if crate::zend_type_core::ptr_is_absent(parent_prop.is_null())
                            || (*parent_prop).prototype != (*prop).prototype
                            || crate::zend_type_core::flags_any_set((*parent_prop).flags, ZEND_ACC_VIRTUAL as uint32_t)
                        {
                            break;
                        }
                        root_prop = parent_prop;
                    }
                }
                let mut prop_table_offset: uint32_t =
                    ((*root_prop).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as uint32_t;
                let ref mut fresh12 = *table.offset(prop_table_offset as isize);
                *fresh12 = prop;
            }
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_verify_hooked_property(
    mut ce: *const zend_class_entry,
    mut prop_info: *mut zend_property_info,
    mut prop_name: *mut zend_string,
) {
    if crate::zend_type_core::ptr_is_absent((*prop_info).hooks.is_null()) {
        return;
    }
    let mut abstract_error: bool = crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_ABSTRACT as uint32_t);
    if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
        && (*prop_info).offset != ZEND_VIRTUAL_PROPERTY_OFFSET
    {
        if zval_get_type(
            (*ce).default_properties_table.offset(
                ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                    (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                ) as uint32_t) as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize) as isize,
            ) as *mut zval,
        ) as ::core::ffi::c_int
            == IS_UNDEF
        {
            (*prop_info).offset = ZEND_VIRTUAL_PROPERTY_OFFSET;
        } else {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Cannot specify default value for virtual hooked property %s::$%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
        && !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
        && zval_get_type(
            (*ce).default_properties_table.offset(
                ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                    (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                ) as uint32_t) as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize) as isize,
            ) as *mut zval,
        ) as ::core::ffi::c_int
            == IS_UNDEF
    {
        (*(*ce).default_properties_table.offset(
            ((*prop_info).offset.wrapping_sub(
                (40 as usize).wrapping_add(
                    (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                ) as uint32_t,
            ) as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize) as isize,
        ))
        .u1
        .type_info = IS_NULL as uint32_t;
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
        let mut func: *const zend_function = *(*prop_info).hooks.offset(i as isize);
        if crate::zend_type_core::ptr_is_present(func.is_null()) {
            if i as zend_property_hook_kind as ::core::ffi::c_uint
                == ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as ::core::ffi::c_uint
                && crate::zend_type_core::flags_any_set((*func).op_array.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
                && crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
                && !(*(*prop_info)
                    .hooks
                    .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
                .is_null()
            {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Get hook of backed property %s::%s with set hook may not return by reference\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
                );
            }
            if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
                abstract_error = false_0 != 0;
            }
        }
        i = i.wrapping_add(1);
    }
    if abstract_error {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"Abstract property %s::$%s must specify at least one abstract hook\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
        && crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_PPP_SET_MASK as uint32_t)
        && ((*(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize))
        .is_null()
            || (*(*prop_info)
                .hooks
                .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
            .is_null())
    {
        let mut prefix: *const ::core::ffi::c_char = if (*(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize))
        .is_null()
        {
            b"Write-only\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"Read-only\0" as *const u8 as *const ::core::ffi::c_char
        };
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"%s virtual property %s::$%s must not specify asymmetric visibility\0" as *const u8
                as *const ::core::ffi::c_char,
            prefix,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_hooked_property_variance_error_ex(
    mut value_param_name: *mut zend_string,
    mut class_name: *mut zend_string,
    mut prop_name: *mut zend_string,
) -> ! {
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Type of parameter $%s of hook %s::$%s::set must be compatible with property type\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*value_param_name).val as *mut ::core::ffi::c_char,
        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
        zend_get_unmangled_property_name(prop_name),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_hooked_property_variance_error(
    mut prop_info: *const zend_property_info,
) -> ! {
    let mut value_param_name: *mut zend_string = (*(**(*prop_info)
        .hooks
        .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
    .op_array
    .arg_info
    .offset(0 as ::core::ffi::c_int as isize))
    .name;
    zend_hooked_property_variance_error_ex(
        value_param_name,
        (*(*prop_info).ce).name,
        (*prop_info).name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_verify_property_hook_variance(
    mut prop_info: *const zend_property_info,
    mut func: *const zend_function,
) -> zend_inheritance_status {
    let mut value_arg_info: *mut zend_arg_info = (*func)
        .op_array
        .arg_info
        .offset(0 as ::core::ffi::c_int as isize)
        as *mut zend_arg_info;
    if !((*value_arg_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
        return INHERITANCE_SUCCESS;
    }
    if !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
        return INHERITANCE_ERROR;
    }
    let mut ce: *mut zend_class_entry = (*prop_info).ce;
    return zend_perform_covariant_type_check(ce, (*prop_info).type_0, ce, (*value_arg_info).type_0)
        as zend_inheritance_status;
}
#[no_mangle]
pub unsafe extern "C" fn zend_do_inheritance_ex(
    mut ce: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
    mut checked: bool,
) {
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if ((*parent_ce).ce_flags
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Interface %s cannot extend class %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*parent_ce).name).val as *mut ::core::ffi::c_char,
            );
        }
    } else if ((*parent_ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Class %s cannot extend enum %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*parent_ce).name).val as *mut ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_FINAL as uint32_t) {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Class %s cannot extend final class %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*parent_ce).name).val as *mut ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t)
            || crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_TRAIT as uint32_t)
        {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Class %s cannot extend %s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                if crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
                    b"interface\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"trait\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*(*parent_ce).name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as uint32_t
        != (*parent_ce).ce_flags
            & ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"%s class %s cannot extend %s class %s\0" as *const u8 as *const ::core::ffi::c_char,
            if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_READONLY_CLASS as uint32_t) {
                b"Readonly\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Non-readonly\0" as *const u8 as *const ::core::ffi::c_char
            },
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            if crate::zend_type_core::flags_any_set((*parent_ce).ce_flags, ZEND_ACC_READONLY_CLASS as uint32_t) {
                b"readonly\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"non-readonly\0" as *const u8 as *const ::core::ffi::c_char
            },
            &raw mut (*(*parent_ce).name).val as *mut ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
        zend_string_release_ex(
            (*ce).c2rust_unnamed.parent_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    (*ce).c2rust_unnamed.parent = parent_ce as *mut zend_class_entry;
    (*ce).default_object_handlers = (*parent_ce).default_object_handlers;
    (*ce).ce_flags |= ZEND_ACC_RESOLVED_PARENT as uint32_t;
    if crate::zend_type_core::value_is_nonzero((*parent_ce).default_properties_count) {
        let mut src: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut dst: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if crate::zend_type_core::value_is_nonzero((*ce).default_properties_count) {
            let mut table: *mut zval =
                (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                    __zend_malloc((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as size_t,
                    ))
                } else if 0 != 0 {
                    if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 8 as usize
                    {
                        _emalloc_8()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 16 as usize
                    {
                        _emalloc_16()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 24 as usize
                    {
                        _emalloc_24()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 32 as usize
                    {
                        _emalloc_32()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 40 as usize
                    {
                        _emalloc_40()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 48 as usize
                    {
                        _emalloc_48()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 56 as usize
                    {
                        _emalloc_56()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 64 as usize
                    {
                        _emalloc_64()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 80 as usize
                    {
                        _emalloc_80()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 96 as usize
                    {
                        _emalloc_96()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 112 as usize
                    {
                        _emalloc_112()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 128 as usize
                    {
                        _emalloc_128()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 160 as usize
                    {
                        _emalloc_160()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 192 as usize
                    {
                        _emalloc_192()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 224 as usize
                    {
                        _emalloc_224()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 256 as usize
                    {
                        _emalloc_256()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 320 as usize
                    {
                        _emalloc_320()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 384 as usize
                    {
                        _emalloc_384()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 448 as usize
                    {
                        _emalloc_448()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 512 as usize
                    {
                        _emalloc_512()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 640 as usize
                    {
                        _emalloc_640()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 768 as usize
                    {
                        _emalloc_768()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 896 as usize
                    {
                        _emalloc_896()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                            ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                                as size_t,
                        ))
                    } else {
                        _emalloc_huge((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                            ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                                as size_t,
                        ))
                    }
                } else {
                    _emalloc((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                        ((*ce).default_properties_count + (*parent_ce).default_properties_count)
                            as size_t,
                    ))
                }) as *mut zval;
            src = (*ce)
                .default_properties_table
                .offset((*ce).default_properties_count as isize) as *mut zval;
            end = table.offset((*parent_ce).default_properties_count as isize);
            dst = end.offset((*ce).default_properties_count as isize);
            (*ce).default_properties_table = table as *mut zval;
            loop {
                dst = dst.offset(-1);
                src = src.offset(-1);
                *dst = *src;
                if !(dst != end) {
                    break;
                }
            }
            if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                free(src as *mut ::core::ffi::c_void);
            } else {
                _efree(src as *mut ::core::ffi::c_void);
            };
            end = (*ce).default_properties_table as *mut zval;
        } else {
            end = (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                __zend_malloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*parent_ce).default_properties_count as size_t),
                )
            } else if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_properties_count as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*parent_ce).default_properties_count as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*parent_ce).default_properties_count as size_t),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*parent_ce).default_properties_count as size_t),
                )
            }) as *mut zval;
            dst = end.offset((*parent_ce).default_properties_count as isize);
            (*ce).default_properties_table = end as *mut zval;
        }
        src = (*parent_ce)
            .default_properties_table
            .offset((*parent_ce).default_properties_count as isize) as *mut zval;
        if ((*parent_ce).type_0 as ::core::ffi::c_int != (*ce).type_0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            loop {
                dst = dst.offset(-1);
                src = src.offset(-1);
                *dst = *src;
                if (*dst).u1.type_info & Z_TYPE_MASK as uint32_t == IS_CONSTANT_AST as uint32_t {
                    (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
                    (*ce).ce_flags |= ZEND_ACC_HAS_AST_PROPERTIES as uint32_t;
                }
                if !(dst != end) {
                    break;
                }
            }
        } else {
            loop {
                dst = dst.offset(-1);
                src = src.offset(-1);
                let mut _z1: *mut zval = dst;
                let mut _z2: *const zval = src;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                (*dst).u2.extra = (*src).u2.extra;
                if (*dst).u1.type_info & Z_TYPE_MASK as uint32_t == IS_CONSTANT_AST as uint32_t {
                    (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
                    (*ce).ce_flags |= ZEND_ACC_HAS_AST_PROPERTIES as uint32_t;
                }
                if !(dst != end) {
                    break;
                }
            }
        }
        (*ce).default_properties_count += (*parent_ce).default_properties_count;
    }
    if crate::zend_type_core::value_is_nonzero((*parent_ce).default_static_members_count) {
        let mut src_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut dst_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end_0: *mut zval = ::core::ptr::null_mut::<zval>();
        if crate::zend_type_core::value_is_nonzero((*ce).default_static_members_count) {
            let mut table_0: *mut zval = (if (*ce).type_0 as ::core::ffi::c_int
                == 1 as ::core::ffi::c_int
            {
                __zend_malloc((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as size_t,
                ))
            } else if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as usize,
                ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                        ((*ce).default_static_members_count
                            + (*parent_ce).default_static_members_count)
                            as size_t,
                    ))
                } else {
                    _emalloc_huge((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                        ((*ce).default_static_members_count
                            + (*parent_ce).default_static_members_count)
                            as size_t,
                    ))
                }
            } else {
                _emalloc((::core::mem::size_of::<zval>() as size_t).wrapping_mul(
                    ((*ce).default_static_members_count + (*parent_ce).default_static_members_count)
                        as size_t,
                ))
            }) as *mut zval;
            src_0 = (*ce)
                .default_static_members_table
                .offset((*ce).default_static_members_count as isize)
                as *mut zval;
            end_0 = table_0.offset((*parent_ce).default_static_members_count as isize);
            dst_0 = end_0.offset((*ce).default_static_members_count as isize);
            (*ce).default_static_members_table = table_0 as *mut zval;
            loop {
                dst_0 = dst_0.offset(-1);
                src_0 = src_0.offset(-1);
                let mut _z1_0: *mut zval = dst_0;
                let mut _z2_0: *const zval = src_0;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if !(dst_0 != end_0) {
                    break;
                }
            }
            if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                free(src_0 as *mut ::core::ffi::c_void);
            } else {
                _efree(src_0 as *mut ::core::ffi::c_void);
            };
            end_0 = (*ce).default_static_members_table as *mut zval;
        } else {
            end_0 = (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                __zend_malloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*parent_ce).default_static_members_count as size_t),
                )
            } else if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*parent_ce).default_static_members_count as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*parent_ce).default_static_members_count as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*parent_ce).default_static_members_count as size_t),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*parent_ce).default_static_members_count as size_t),
                )
            }) as *mut zval;
            dst_0 = end_0.offset((*parent_ce).default_static_members_count as isize);
            (*ce).default_static_members_table = end_0 as *mut zval;
        }
        src_0 = (*parent_ce)
            .default_static_members_table
            .offset((*parent_ce).default_static_members_count as isize)
            as *mut zval;
        loop {
            dst_0 = dst_0.offset(-1);
            src_0 = src_0.offset(-1);
            if zval_get_type(src_0) as ::core::ffi::c_int == IS_INDIRECT {
                (*dst_0).value.zv = (*src_0).value.zv;
                (*dst_0).u1.type_info = IS_INDIRECT as uint32_t;
            } else {
                (*dst_0).value.zv = src_0 as *mut zval;
                (*dst_0).u1.type_info = IS_INDIRECT as uint32_t;
            }
            if zval_get_type((*dst_0).value.zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
                (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
                (*ce).ce_flags |= ZEND_ACC_HAS_AST_STATICS as uint32_t;
            }
            if !(dst_0 != end_0) {
                break;
            }
        }
        (*ce).default_static_members_count += (*parent_ce).default_static_members_count;
        if crate::zend_type_core::ptr_is_absent((*ce).static_members_table__ptr.is_null()) {
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                && (*(*ce).info.internal.module).type_0 as ::core::ffi::c_int == MODULE_PERSISTENT
            {
                (*ce).static_members_table__ptr = zend_map_ptr_new() as *mut zval;
            }
        }
    }
    let mut __ht: *const HashTable = &raw mut (*ce).properties_info;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            property_info = (*_z).value.ptr as *mut zend_property_info;
            if (*property_info).ce == ce {
                if crate::zend_type_core::flags_any_set((*property_info).flags, ZEND_ACC_STATIC as uint32_t) {
                    (*property_info).offset = (*property_info)
                        .offset
                        .wrapping_add((*parent_ce).default_static_members_count as uint32_t);
                } else if (*property_info).offset != ZEND_VIRTUAL_PROPERTY_OFFSET {
                    (*property_info).offset = ((*property_info).offset as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ((*parent_ce).default_properties_count as usize)
                                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                                as ::core::ffi::c_ulong,
                        ) as uint32_t as uint32_t;
                }
            }
        }
        _p = _p.offset(1);
    }
    if zend_hash_num_elements(&raw mut (*parent_ce).properties_info) != 0 {
        zend_hash_extend(
            &raw mut (*ce).properties_info,
            zend_hash_num_elements(&raw mut (*ce).properties_info).wrapping_add(
                zend_hash_num_elements(&raw mut (*parent_ce).properties_info),
            ),
            0 as ::core::ffi::c_int != 0,
        );
        let mut __ht_0: *const HashTable = &raw mut (*parent_ce).properties_info;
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
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p_0).key as *mut zend_string;
                property_info = (*_z_0).value.ptr as *mut zend_property_info;
                do_inherit_property(property_info, key, ce);
            }
            _p_0 = _p_0.offset(1);
        }
    }
    if crate::zend_type_core::value_is_nonzero((*ce).num_hooked_props) {
        let mut __ht_1: *const HashTable = &raw mut (*ce).properties_info;
        let mut _p_1: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p_1).key as *mut zend_string;
                property_info = (*_z_1).value.ptr as *mut zend_property_info;
                if (*property_info).ce == ce && crate::zend_type_core::ptr_is_present((*property_info).hooks.is_null()) {
                    zend_verify_hooked_property(ce, property_info, key);
                }
            }
            _p_1 = _p_1.offset(1);
        }
    }
    if zend_hash_num_elements(&raw mut (*parent_ce).constants_table) != 0 {
        let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        zend_hash_extend(
            &raw mut (*ce).constants_table,
            zend_hash_num_elements(&raw mut (*ce).constants_table).wrapping_add(
                zend_hash_num_elements(&raw mut (*parent_ce).constants_table),
            ),
            0 as ::core::ffi::c_int != 0,
        );
        let mut __ht_2: *const HashTable = &raw mut (*parent_ce).constants_table;
        let mut _p_2: *mut Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_2: *const Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset((*__ht_2).nNumUsed as isize);
        while _p_2 != _end_2 as *mut Bucket {
            let mut _z_2: *mut zval = &raw mut (*_p_2).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_2 = (*_z_2).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p_2).key as *mut zend_string;
                c = (*_z_2).value.ptr as *mut zend_class_constant;
                do_inherit_class_constant(key, c, ce);
            }
            _p_2 = _p_2.offset(1);
        }
    }
    if zend_hash_num_elements(&raw mut (*parent_ce).function_table) != 0 {
        zend_hash_extend(
            &raw mut (*ce).function_table,
            zend_hash_num_elements(&raw mut (*ce).function_table)
                .wrapping_add(zend_hash_num_elements(&raw mut (*parent_ce).function_table)),
            0 as ::core::ffi::c_int != 0,
        );
        let mut flags: uint32_t = (ZEND_INHERITANCE_LAZY_CHILD_CLONE
            | ZEND_INHERITANCE_SET_CHILD_CHANGED
            | ZEND_INHERITANCE_SET_CHILD_PROTO
            | ZEND_INHERITANCE_RESET_CHILD_OVERRIDE) as uint32_t;
        if !checked {
            flags |= (ZEND_INHERITANCE_CHECK_PROTO | ZEND_INHERITANCE_CHECK_VISIBILITY) as uint32_t;
        }
        let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
        let mut __ht_3: *const HashTable = &raw mut (*parent_ce).function_table;
        let mut _p_3: *mut Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_3: *const Bucket = (*__ht_3)
            .c2rust_unnamed
            .arData
            .offset((*__ht_3).nNumUsed as isize);
        while _p_3 != _end_3 as *mut Bucket {
            let mut _z_3: *mut zval = &raw mut (*_p_3).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_3 = (*_z_3).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p_3).key as *mut zend_string;
                func = (*_z_3).value.ptr as *mut zend_function;
                do_inherit_method(key, func, ce, 0 as ::core::ffi::c_int != 0, flags);
            }
            _p_3 = _p_3.offset(1);
        }
    }
    do_inherit_parent_constructor(ce);
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        if crate::zend_type_core::value_is_nonzero((*parent_ce).num_interfaces) {
            zend_do_inherit_interfaces(ce, parent_ce);
        }
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t) {
            (*ce).ce_flags |= ZEND_ACC_EXPLICIT_ABSTRACT_CLASS as uint32_t;
        }
    }
    (*ce).ce_flags |= (*parent_ce).ce_flags
        & (ZEND_HAS_STATIC_IN_METHODS
            | ZEND_ACC_HAS_TYPE_HINTS
            | ZEND_ACC_HAS_READONLY_PROPS
            | ZEND_ACC_USE_GUARDS
            | ZEND_ACC_NOT_SERIALIZABLE
            | ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn check_trait_property_or_constant_value_compatibility(
    mut ce: *mut zend_class_entry,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> bool {
    let mut is_compatible: bool = false;
    let mut op1_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (zval_get_type(op1) as ::core::ffi::c_int == 11 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut _z1: *mut zval = &raw mut op1_tmp;
        let mut _z2: *const zval = op1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            if (zval_gc_flags((*_gc).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                == 0
                || zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                    == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zend_gc_addref(&raw mut (*_gc).gc);
            } else {
                zval_copy_ctor_func(_z1 as *mut zval);
            }
        }
        if (zval_update_constant_ex(&raw mut op1_tmp, ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(&raw mut op1_tmp);
            return false_0 != 0;
        }
        op1 = &raw mut op1_tmp;
    }
    if (zval_get_type(op2) as ::core::ffi::c_int == 11 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut _z1_0: *mut zval = &raw mut op2_tmp;
        let mut _z2_0: *const zval = op2;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            if (zval_gc_flags((*_gc_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                == 0
                || zval_gc_type((*_gc_0).gc.u.type_info) as ::core::ffi::c_int
                    == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            } else {
                zval_copy_ctor_func(_z1_0 as *mut zval);
            }
        }
        if (zval_update_constant_ex(&raw mut op2_tmp, ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(&raw mut op2_tmp);
            return false_0 != 0;
        }
        op2 = &raw mut op2_tmp;
    }
    is_compatible = fast_is_identical_function(op1 as *mut zval, op2 as *mut zval);
    if op1 == &raw mut op1_tmp {
        zval_ptr_dtor_nogc(&raw mut op1_tmp);
    }
    if op2 == &raw mut op2_tmp {
        zval_ptr_dtor_nogc(&raw mut op2_tmp);
    }
    return is_compatible;
}
unsafe extern "C" fn do_inherit_constant_check(
    mut ce: *mut zend_class_entry,
    mut parent_constant: *const zend_class_constant,
    mut name: *mut zend_string,
) -> bool {
    let mut zv: *mut zval =
        zend_hash_find_known_hash(&raw mut (*ce).constants_table, name) as *mut zval;
    if crate::zend_type_core::ptr_is_absent(zv.is_null()) {
        return true_0 != 0;
    }
    let mut child_constant: *mut zend_class_constant = (*zv).value.ptr as *mut zend_class_constant;
    if (*parent_constant).ce != (*child_constant).ce
        && crate::zend_type_core::flags_any_set((*parent_constant).value.u2.constant_flags, ZEND_ACC_FINAL as uint32_t)
    {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"%s::%s cannot override final constant %s::%s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*child_constant).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*(*parent_constant).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
    }
    if (*child_constant).ce != (*parent_constant).ce && (*child_constant).ce != ce {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"%s %s inherits both %s::%s and %s::%s, which is ambiguous\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_get_object_type_uc(ce),
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*(*child_constant).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*(*parent_constant).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
    }
    if ((*child_constant).value.u2.constant_flags
        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
        > (*parent_constant).value.u2.constant_flags
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"Access level to %s::%s must be %s (as in %s %s)%s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            zend_visibility_string((*parent_constant).value.u2.constant_flags),
            zend_get_object_type((*parent_constant).ce),
            &raw mut (*(*(*parent_constant).ce).name).val as *mut ::core::ffi::c_char,
            if crate::zend_type_core::flags_any_set((*parent_constant).value.u2.constant_flags, ZEND_ACC_PUBLIC as uint32_t) {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b" or weaker\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if crate::zend_type_core::flags_are_clear((*parent_constant).value.u2.constant_flags, ZEND_ACC_PRIVATE as uint32_t)
        && (*parent_constant).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        let mut status: inheritance_status =
            class_constant_types_compatible(parent_constant, child_constant);
        if status as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int {
            emit_incompatible_class_constant_error(child_constant, parent_constant, name);
        } else if status as ::core::ffi::c_int == INHERITANCE_UNRESOLVED as ::core::ffi::c_int {
            add_class_constant_compatibility_obligation(ce, child_constant, parent_constant, name);
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn do_inherit_iface_constant(
    mut name: *mut zend_string,
    mut c: *mut zend_class_constant,
    mut ce: *mut zend_class_entry,
    mut iface: *const zend_class_entry,
) {
    if do_inherit_constant_check(ce, c, name) {
        let mut ct: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int == IS_CONSTANT_AST {
            (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
            (*ce).ce_flags |= ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
            if crate::zend_type_core::flags_any_set((*iface).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
                ct = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    ::core::mem::size_of::<zend_class_constant>() as size_t,
                ) as *mut zend_class_constant;
                memcpy(
                    ct as *mut ::core::ffi::c_void,
                    c as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_class_constant>() as size_t,
                );
                c = ct;
                (*c).value.u2.constant_flags |= CONST_OWNED as uint32_t;
            }
        }
        if crate::zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS) {
            ct = (if 1 as ::core::ffi::c_int != 0 {
                __zend_malloc(::core::mem::size_of::<zend_class_constant>() as size_t)
            } else if 0 != 0 {
                if ::core::mem::size_of::<zend_class_constant>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_class_constant>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_class_constant>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_class_constant>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_class_constant>() as size_t)
            }) as *mut zend_class_constant;
            memcpy(
                ct as *mut ::core::ffi::c_void,
                c as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_class_constant>() as size_t,
            );
            c = ct;
        }
        zend_hash_update_ptr(
            &raw mut (*ce).constants_table,
            name as *mut zend_string,
            c as *mut ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn do_interface_implementation(
    mut ce: *mut zend_class_entry,
    mut iface: *mut zend_class_entry,
) {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut flags: uint32_t =
        (ZEND_INHERITANCE_CHECK_PROTO | ZEND_INHERITANCE_CHECK_VISIBILITY) as uint32_t;
    if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
        flags |= (ZEND_INHERITANCE_LAZY_CHILD_CLONE
            | ZEND_INHERITANCE_SET_CHILD_PROTO
            | ZEND_INHERITANCE_RESET_CHILD_OVERRIDE) as uint32_t;
    } else {
        flags |=
            (ZEND_INHERITANCE_LAZY_CHILD_CLONE | ZEND_INHERITANCE_RESET_CHILD_OVERRIDE) as uint32_t;
    }
    let mut __ht: *const HashTable = &raw mut (*iface).constants_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p).key as *mut zend_string;
            c = (*_z).value.ptr as *mut zend_class_constant;
            do_inherit_iface_constant(key, c, ce, iface);
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw mut (*iface).function_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p_0).key as *mut zend_string;
            func = (*_z_0).value.ptr as *mut zend_function;
            do_inherit_method(key, func, ce, 1 as ::core::ffi::c_int != 0, flags);
        }
        _p_0 = _p_0.offset(1);
    }
    zend_hash_extend(
        &raw mut (*ce).properties_info,
        zend_hash_num_elements(&raw mut (*ce).properties_info)
            .wrapping_add(zend_hash_num_elements(&raw mut (*iface).properties_info)),
        0 as ::core::ffi::c_int != 0,
    );
    let mut prop: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut __ht_1: *const HashTable = &raw mut (*iface).properties_info;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht_1).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht_1).nNumUsed.wrapping_sub(_idx);
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z_1: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht_1).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p_1: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p_1).h;
            __key = (*_p_1).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = __key;
            prop = (*_z_1).value.ptr as *mut zend_property_info;
            do_inherit_property(prop, key, ce);
        }
        _count = _count.wrapping_sub(1);
    }
    do_implement_interface(ce, iface);
    if crate::zend_type_core::value_is_nonzero((*iface).num_interfaces) {
        zend_do_inherit_interfaces(ce, iface);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_do_implement_interface(
    mut ce: *mut zend_class_entry,
    mut iface: *mut zend_class_entry,
) {
    let mut ignore: bool = false_0 != 0;
    let mut current_iface_num: uint32_t = (*ce).num_interfaces;
    let mut parent_iface_num: uint32_t = if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
        (*(*ce).c2rust_unnamed.parent).num_interfaces
    } else {
        0 as uint32_t
    };
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*ce).num_interfaces {
        if (*(*ce).c2rust_unnamed_1.interfaces.offset(i as isize)).is_null() {
            (*ce).num_interfaces = (*ce).num_interfaces.wrapping_sub(1);
            memmove(
                (*ce).c2rust_unnamed_1.interfaces.offset(i as isize) as *mut ::core::ffi::c_void,
                (*ce)
                    .c2rust_unnamed_1
                    .interfaces
                    .offset(i as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                    .wrapping_mul((*ce).num_interfaces.wrapping_sub(i) as size_t),
            );
            i = i.wrapping_sub(1);
        } else if *(*ce).c2rust_unnamed_1.interfaces.offset(i as isize) == iface {
            if (i < parent_iface_num) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                ignore = true_0 != 0;
            } else {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Class %s cannot implement previously implemented interface %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*iface).name).val as *mut ::core::ffi::c_char,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    if ignore {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        let mut __ht: *const HashTable = &raw mut (*iface).constants_table;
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
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p).key as *mut zend_string;
                c = (*_z).value.ptr as *mut zend_class_constant;
                do_inherit_constant_check(ce, c, key);
            }
            _p = _p.offset(1);
        }
    } else {
        if (*ce).num_interfaces >= current_iface_num {
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                current_iface_num = current_iface_num.wrapping_add(1);
                (*ce).c2rust_unnamed_1.interfaces = realloc(
                    (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                        .wrapping_mul(current_iface_num as size_t),
                ) as *mut *mut zend_class_entry
                    as *mut *mut zend_class_entry;
            } else {
                current_iface_num = current_iface_num.wrapping_add(1);
                (*ce).c2rust_unnamed_1.interfaces = _erealloc(
                    (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                        .wrapping_mul(current_iface_num as size_t),
                ) as *mut *mut zend_class_entry
                    as *mut *mut zend_class_entry;
            }
        }
        let fresh1 = (*ce).num_interfaces;
        (*ce).num_interfaces = (*ce).num_interfaces.wrapping_add(1);
        let ref mut fresh2 = *(*ce).c2rust_unnamed_1.interfaces.offset(fresh1 as isize);
        *fresh2 = iface as *mut zend_class_entry;
        do_interface_implementation(ce, iface);
    };
}
unsafe extern "C" fn zend_do_implement_interfaces(
    mut ce: *mut zend_class_entry,
    mut interfaces: *mut *mut zend_class_entry,
) {
    let mut num_parent_interfaces: uint32_t = if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
        (*(*ce).c2rust_unnamed.parent).num_interfaces
    } else {
        0 as uint32_t
    };
    let mut num_interfaces: uint32_t = num_parent_interfaces;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < (*ce).num_interfaces {
        let mut iface: *mut zend_class_entry =
            *interfaces.offset(num_parent_interfaces.wrapping_add(i) as isize);
        if crate::zend_type_core::flags_are_clear((*iface).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            add_dependency_obligation(ce, iface);
        }
        if ((*iface).ce_flags & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            _efree(interfaces as *mut ::core::ffi::c_void);
            zend_error_noreturn(
                E_ERROR,
                b"%s cannot implement %s - it is not an interface\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*iface).name).val as *mut ::core::ffi::c_char,
            );
        }
        let mut j: uint32_t = 0 as uint32_t;
        while j < num_interfaces {
            if *interfaces.offset(j as isize) == iface {
                if j >= num_parent_interfaces {
                    _efree(interfaces as *mut ::core::ffi::c_void);
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"%s %s cannot implement previously implemented interface %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        zend_get_object_type_uc(ce),
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*iface).name).val as *mut ::core::ffi::c_char,
                    );
                }
                let mut __ht: *const HashTable = &raw mut (*iface).constants_table;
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
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        key = (*_p).key as *mut zend_string;
                        c = (*_z).value.ptr as *mut zend_class_constant;
                        do_inherit_constant_check(ce, c, key);
                    }
                    _p = _p.offset(1);
                }
                iface = ::core::ptr::null_mut::<zend_class_entry>();
                break;
            } else {
                j = j.wrapping_add(1);
            }
        }
        if crate::zend_type_core::ptr_is_present(iface.is_null()) {
            let ref mut fresh13 = *interfaces.offset(num_interfaces as isize);
            *fresh13 = iface;
            num_interfaces = num_interfaces.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
        i = 0 as uint32_t;
        while i < (*ce).num_interfaces {
            zend_string_release_ex(
                (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).name
                    as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).lc_name
                    as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            i = i.wrapping_add(1);
        }
        _efree((*ce).c2rust_unnamed_1.interface_names as *mut ::core::ffi::c_void);
    }
    (*ce).num_interfaces = num_interfaces;
    (*ce).c2rust_unnamed_1.interfaces = interfaces as *mut *mut zend_class_entry;
    (*ce).ce_flags |= ZEND_ACC_RESOLVED_INTERFACES as uint32_t;
    i = 0 as uint32_t;
    while i < num_parent_interfaces {
        do_implement_interface(
            ce,
            *(*ce).c2rust_unnamed_1.interfaces.offset(i as isize) as *mut zend_class_entry,
        );
        i = i.wrapping_add(1);
    }
    while i < num_interfaces {
        do_interface_implementation(
            ce,
            *(*ce).c2rust_unnamed_1.interfaces.offset(i as isize) as *mut zend_class_entry,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_inheritance_check_override(mut ce: *const zend_class_entry) {
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        return;
    }
    let mut __ht: *const HashTable = &raw const (*ce).function_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            let mut f: *mut zend_function = (*_z).value.ptr as *mut zend_function;
            if crate::zend_type_core::flags_any_set((*f).common.fn_flags, ZEND_ACC_OVERRIDE as uint32_t) {
                zend_error_at_noreturn(
                    E_COMPILE_ERROR,
                    (*f).op_array.filename,
                    (*f).op_array.line_start,
                    b"%s::%s() has #[\\Override] attribute, but no matching parent method exists\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if crate::zend_type_core::ptr_is_present(f.is_null()) && crate::zend_type_core::ptr_is_present((*f).common.scope.is_null()) {
                        &raw mut (*(*(*f).common.scope).name).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*f).common.function_name).val as *mut ::core::ffi::c_char,
                );
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw const (*ce).properties_info;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            let mut prop: *mut zend_property_info = (*_z_0).value.ptr as *mut zend_property_info;
            if crate::zend_type_core::flags_any_set((*prop).flags, ZEND_ACC_OVERRIDE as uint32_t) {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"%s::$%s has #[\\Override] attribute, but no matching parent property exists\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    zend_get_unmangled_property_name((*prop).name),
                );
            }
            if crate::zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                let mut i: uint32_t = 0 as uint32_t;
                while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                    let mut f_0: *mut zend_function = *(*prop).hooks.offset(i as isize);
                    if crate::zend_type_core::ptr_is_present(f_0.is_null()) && crate::zend_type_core::flags_any_set((*f_0).common.fn_flags, ZEND_ACC_OVERRIDE as uint32_t)
                    {
                        zend_error_at_noreturn(
                            E_COMPILE_ERROR,
                            (*f_0).op_array.filename,
                            (*f_0).op_array.line_start,
                            b"%s::%s() has #[\\Override] attribute, but no matching parent method exists\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if crate::zend_type_core::ptr_is_present(f_0.is_null()) && crate::zend_type_core::ptr_is_present((*f_0).common.scope.is_null()) {
                                &raw mut (*(*(*f_0).common.scope).name).val
                                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            &raw mut (*(*f_0).common.function_name).val
                                as *mut ::core::ffi::c_char,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        _p_0 = _p_0.offset(1);
    }
}
unsafe extern "C" fn fixup_trait_scope(
    mut fn_0: *const zend_function,
    mut ce: *mut zend_class_entry,
) -> *mut zend_class_entry {
    return if crate::zend_type_core::flags_any_set((*(*fn_0).common.scope).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        ce
    } else {
        (*fn_0).common.scope
    };
}
unsafe extern "C" fn zend_add_trait_method(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut key: *mut zend_string,
    mut fn_0: *mut zend_function,
) {
    let mut existing_fn: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut new_fn: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    existing_fn = zend_hash_find_ptr(&raw mut (*ce).function_table, key as *mut zend_string)
        as *mut zend_function;
    if crate::zend_type_core::ptr_is_present(existing_fn.is_null()) {
        if (*existing_fn).op_array.opcodes == (*fn_0).op_array.opcodes
            && (*existing_fn).common.fn_flags & ZEND_ACC_PPP_MASK as uint32_t
                == (*fn_0).common.fn_flags & ZEND_ACC_PPP_MASK as uint32_t
            && crate::zend_type_core::flags_any_set((*(*existing_fn).common.scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
        {
            return;
        }
        if crate::zend_type_core::flags_any_set((*fn_0).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
            do_inheritance_check_on_method(
                existing_fn,
                fixup_trait_scope(existing_fn, ce),
                fn_0,
                fixup_trait_scope(fn_0, ce),
                ce,
                ::core::ptr::null_mut::<zval>(),
                (ZEND_INHERITANCE_CHECK_PROTO | ZEND_INHERITANCE_RESET_CHILD_OVERRIDE) as uint32_t,
            );
            return;
        }
        if (*existing_fn).common.scope == ce {
            return;
        } else if ((*(*existing_fn).common.scope).ce_flags
            & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t
            != 0
            && (*existing_fn).common.fn_flags
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Trait method %s::%s has not been applied as %s::%s, because of collision with %s::%s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*fn_0).common.scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fn_0).common.function_name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*(*existing_fn).common.scope).name).val
                    as *mut ::core::ffi::c_char,
                &raw mut (*(*existing_fn).common.function_name).val
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    if (crate::zend_type_core::value_is_one((*fn_0).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        new_fn = zend_arena_alloc(
            &raw mut compiler_globals.arena,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        ) as *mut zend_function;
        memcpy(
            new_fn as *mut ::core::ffi::c_void,
            fn_0 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*new_fn).common.fn_flags |= ZEND_ACC_ARENA_ALLOCATED as uint32_t;
    } else {
        new_fn = zend_arena_alloc(
            &raw mut compiler_globals.arena,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        ) as *mut zend_function;
        memcpy(
            new_fn as *mut ::core::ffi::c_void,
            fn_0 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
        (*new_fn).op_array.fn_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;
    }
    (*new_fn).common.fn_flags |= ZEND_ACC_TRAIT_CLONE as uint32_t;
    (*new_fn).common.function_name = name;
    function_add_ref(new_fn);
    fn_0 = zend_hash_update_ptr(
        &raw mut (*ce).function_table,
        key as *mut zend_string,
        new_fn as *mut ::core::ffi::c_void,
    ) as *mut zend_function;
    zend_add_magic_method(ce, fn_0, key);
}
unsafe extern "C" fn zend_fixup_trait_method(
    mut fn_0: *mut zend_function,
    mut ce: *mut zend_class_entry,
) {
    if crate::zend_type_core::flags_any_set((*(*fn_0).common.scope).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        (*fn_0).common.scope = ce;
        if crate::zend_type_core::flags_any_set((*fn_0).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
            (*ce).ce_flags |= ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
        }
        if (*fn_0).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
            && crate::zend_type_core::ptr_is_present((*fn_0).op_array.static_variables.is_null())
        {
            (*ce).ce_flags |= ZEND_HAS_STATIC_IN_METHODS as uint32_t;
        }
    }
}
unsafe extern "C" fn zend_traits_check_private_final_inheritance(
    mut original_fn_flags: uint32_t,
    mut fn_copy: *const zend_function,
    mut name: *const zend_string,
) {
    if crate::zend_type_core::flags_are_clear(original_fn_flags, ZEND_ACC_FINAL as uint32_t)
        && (*fn_copy).common.fn_flags & (ZEND_ACC_PRIVATE | ZEND_ACC_FINAL) as uint32_t
            == (ZEND_ACC_PRIVATE | ZEND_ACC_FINAL) as uint32_t
        && !((*name).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw const (*name).val as *const ::core::ffi::c_char,
                (*name).len,
                b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)
    {
        zend_error(
            E_COMPILE_WARNING,
            b"Private methods cannot be final as they are never overridden by other classes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_traits_copy_functions(
    mut fnname: *mut zend_string,
    mut fn_0: *mut zend_function,
    mut ce: *mut zend_class_entry,
    mut exclude_table: *mut HashTable,
    mut aliases: *mut *mut zend_class_entry,
) {
    let mut alias: *mut zend_trait_alias = ::core::ptr::null_mut::<zend_trait_alias>();
    let mut alias_ptr: *mut *mut zend_trait_alias =
        ::core::ptr::null_mut::<*mut zend_trait_alias>();
    let mut fn_copy: zend_function = _zend_function { type_0: 0 };
    let mut i: ::core::ffi::c_int = 0;
    if crate::zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
        alias_ptr = (*ce).trait_aliases;
        alias = *alias_ptr;
        i = 0 as ::core::ffi::c_int;
        while crate::zend_type_core::ptr_is_present(alias.is_null()) {
            if crate::zend_type_core::ptr_is_present((*alias).alias.is_null())
                && (*fn_0).common.scope == *aliases.offset(i as isize)
                && ((*(*alias).trait_method.method_name).len == (*fnname).len
                    && zend_binary_strcasecmp(
                        &raw mut (*(*alias).trait_method.method_name).val
                            as *mut ::core::ffi::c_char,
                        (*(*alias).trait_method.method_name).len,
                        &raw mut (*fnname).val as *mut ::core::ffi::c_char,
                        (*fnname).len,
                    ) == 0)
            {
                fn_copy = *fn_0;
                if crate::zend_type_core::flags_any_set((*alias).modifiers, ZEND_ACC_PPP_MASK as uint32_t) {
                    fn_copy.common.fn_flags = (*alias).modifiers
                        | (*fn_0).common.fn_flags & !ZEND_ACC_PPP_MASK as uint32_t;
                } else {
                    fn_copy.common.fn_flags = (*alias).modifiers | (*fn_0).common.fn_flags;
                }
                zend_traits_check_private_final_inheritance(
                    (*fn_0).common.fn_flags,
                    &raw mut fn_copy,
                    (*alias).alias,
                );
                let mut lcname: *mut zend_string = zend_string_tolower((*alias).alias);
                zend_add_trait_method(ce, (*alias).alias, lcname, &raw mut fn_copy);
                zend_string_release_ex(lcname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            }
            alias_ptr = alias_ptr.offset(1);
            alias = *alias_ptr;
            i += 1;
        }
    }
    if crate::zend_type_core::ptr_is_absent(exclude_table.is_null())
        || zend_hash_find(exclude_table, fnname as *mut zend_string).is_null()
    {
        memcpy(
            &raw mut fn_copy as *mut ::core::ffi::c_void,
            fn_0 as *const ::core::ffi::c_void,
            if (*fn_0).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                ::core::mem::size_of::<zend_op_array>() as size_t
            } else {
                ::core::mem::size_of::<zend_internal_function>() as size_t
            },
        );
        if crate::zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
            alias_ptr = (*ce).trait_aliases;
            alias = *alias_ptr;
            i = 0 as ::core::ffi::c_int;
            while crate::zend_type_core::ptr_is_present(alias.is_null()) {
                if crate::zend_type_core::ptr_is_absent((*alias).alias.is_null())
                    && crate::zend_type_core::value_is_nonzero((*alias).modifiers)
                    && (*fn_0).common.scope == *aliases.offset(i as isize)
                    && ((*(*alias).trait_method.method_name).len == (*fnname).len
                        && zend_binary_strcasecmp(
                            &raw mut (*(*alias).trait_method.method_name).val
                                as *mut ::core::ffi::c_char,
                            (*(*alias).trait_method.method_name).len,
                            &raw mut (*fnname).val as *mut ::core::ffi::c_char,
                            (*fnname).len,
                        ) == 0)
                {
                    if crate::zend_type_core::flags_any_set((*alias).modifiers, ZEND_ACC_PPP_MASK as uint32_t) {
                        fn_copy.common.fn_flags = (*alias).modifiers
                            | (*fn_0).common.fn_flags & !ZEND_ACC_PPP_MASK as uint32_t;
                    } else {
                        fn_copy.common.fn_flags = (*alias).modifiers | (*fn_0).common.fn_flags;
                    }
                }
                alias_ptr = alias_ptr.offset(1);
                alias = *alias_ptr;
                i += 1;
            }
        }
        zend_traits_check_private_final_inheritance(
            (*fn_0).common.fn_flags,
            &raw mut fn_copy,
            fnname,
        );
        zend_add_trait_method(ce, (*fn_0).common.function_name, fnname, &raw mut fn_copy);
    }
}
unsafe extern "C" fn zend_check_trait_usage(
    mut ce: *const zend_class_entry,
    mut trait_0: *const zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
) -> uint32_t {
    if ((*trait_0).ce_flags & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t
        != ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_error_noreturn(
            E_COMPILE_ERROR,
            b"Class %s is not a trait, Only traits may be used in 'as' and 'insteadof' statements\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
        );
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*ce).num_traits {
        if *traits.offset(i as isize) == trait_0 as *mut zend_class_entry {
            return i;
        }
        i = i.wrapping_add(1);
    }
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Required Trait %s wasn't added to %s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_traits_init_trait_structures(
    mut ce: *mut zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
    mut exclude_tables_ptr: *mut *mut *mut HashTable,
    mut aliases_ptr: *mut *mut *mut zend_class_entry,
) {
    let mut i: size_t = 0;
    let mut j: size_t = 0 as size_t;
    let mut cur_precedence: *mut zend_trait_precedence =
        ::core::ptr::null_mut::<zend_trait_precedence>();
    let mut cur_method_ref: *mut zend_trait_method_reference =
        ::core::ptr::null_mut::<zend_trait_method_reference>();
    let mut lc_trait_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut exclude_tables: *mut *mut HashTable = ::core::ptr::null_mut::<*mut HashTable>();
    let mut aliases: *mut *mut zend_class_entry = ::core::ptr::null_mut::<*mut zend_class_entry>();
    let mut trait_0: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
        exclude_tables = _ecalloc(
            (*ce).num_traits as size_t,
            ::core::mem::size_of::<*mut HashTable>() as size_t,
        ) as *mut *mut HashTable;
        i = 0 as size_t;
        let mut precedences: *mut *mut zend_trait_precedence = (*ce).trait_precedences;
        (*ce).trait_precedences = ::core::ptr::null_mut::<*mut zend_trait_precedence>();
        loop {
            cur_precedence = *precedences.offset(i as isize);
            if crate::zend_type_core::ptr_is_absent(cur_precedence.is_null()) {
                break;
            }
            cur_method_ref = &raw mut (*cur_precedence).trait_method;
            lc_trait_name = zend_string_tolower((*cur_method_ref).class_name);
            trait_0 = zend_hash_find_ptr(
                executor_globals.class_table,
                lc_trait_name as *mut zend_string,
            ) as *mut zend_class_entry;
            zend_string_release_ex(
                lc_trait_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if crate::zend_type_core::ptr_is_absent(trait_0.is_null()) || crate::zend_type_core::flags_are_clear((*trait_0).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Could not find trait %s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*cur_method_ref).class_name).val as *mut ::core::ffi::c_char,
                );
            }
            zend_check_trait_usage(ce, trait_0, traits);
            lcname = zend_string_tolower((*cur_method_ref).method_name);
            if !zend_hash_exists(
                &raw mut (*trait_0).function_table,
                lcname as *mut zend_string,
            ) {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"A precedence rule was defined for %s::%s but this method does not exist\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*cur_method_ref).method_name).val as *mut ::core::ffi::c_char,
                );
            }
            j = 0 as size_t;
            while j < (*cur_precedence).num_excludes as size_t {
                let mut class_name: *mut zend_string =
                    *(&raw mut (*cur_precedence).exclude_class_names as *mut *mut zend_string)
                        .offset(j as isize);
                let mut exclude_ce: *mut zend_class_entry =
                    ::core::ptr::null_mut::<zend_class_entry>();
                let mut trait_num: uint32_t = 0;
                lc_trait_name = zend_string_tolower(class_name);
                exclude_ce = zend_hash_find_ptr(
                    executor_globals.class_table,
                    lc_trait_name as *mut zend_string,
                ) as *mut zend_class_entry;
                zend_string_release_ex(
                    lc_trait_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if crate::zend_type_core::ptr_is_absent(exclude_ce.is_null()) || crate::zend_type_core::flags_are_clear((*exclude_ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
                {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Could not find trait %s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    );
                }
                trait_num = zend_check_trait_usage(ce, exclude_ce, traits);
                if (*exclude_tables.offset(trait_num as isize)).is_null() {
                    let ref mut fresh16 = *exclude_tables.offset(trait_num as isize);
                    *fresh16 = (if 0 != 0 {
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
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                        } else {
                            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                    }) as *mut HashTable;
                    _zend_hash_init(
                        *exclude_tables.offset(trait_num as isize),
                        0 as uint32_t,
                        None,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                if zend_hash_add_empty_element(
                    *exclude_tables.offset(trait_num as isize),
                    lcname as *mut zend_string,
                )
                .is_null()
                {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Failed to evaluate a trait precedence (%s). Method of trait %s was defined to be excluded multiple times\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(**precedences.offset(i as isize))
                            .trait_method
                            .method_name)
                            .val as *mut ::core::ffi::c_char,
                        &raw mut (*(*exclude_ce).name).val as *mut ::core::ffi::c_char,
                    );
                }
                if trait_0 == exclude_ce {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Inconsistent insteadof definition. The method %s is to be used from %s, but %s is also on the exclude list\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*cur_method_ref).method_name).val
                            as *mut ::core::ffi::c_char,
                        &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                    );
                }
                j = j.wrapping_add(1);
            }
            zend_string_release_ex(lcname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            i = i.wrapping_add(1);
        }
        (*ce).trait_precedences = precedences;
    }
    if crate::zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
        i = 0 as size_t;
        while !(*(*ce).trait_aliases.offset(i as isize)).is_null() {
            i = i.wrapping_add(1);
        }
        aliases = _ecalloc(i, ::core::mem::size_of::<*mut zend_class_entry>() as size_t)
            as *mut *mut zend_class_entry;
        i = 0 as size_t;
        while !(*(*ce).trait_aliases.offset(i as isize)).is_null() {
            let mut cur_alias: *const zend_trait_alias = *(*ce).trait_aliases.offset(i as isize);
            cur_method_ref = &raw mut (**(*ce).trait_aliases.offset(i as isize)).trait_method;
            lcname = zend_string_tolower((*cur_method_ref).method_name);
            if crate::zend_type_core::ptr_is_present((*cur_method_ref).class_name.is_null()) {
                lc_trait_name = zend_string_tolower((*cur_method_ref).class_name);
                trait_0 = zend_hash_find_ptr(
                    executor_globals.class_table,
                    lc_trait_name as *mut zend_string,
                ) as *mut zend_class_entry;
                zend_string_release_ex(
                    lc_trait_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if crate::zend_type_core::ptr_is_absent(trait_0.is_null()) || crate::zend_type_core::flags_are_clear((*trait_0).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"Could not find trait %s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*cur_method_ref).class_name).val as *mut ::core::ffi::c_char,
                    );
                }
                zend_check_trait_usage(ce, trait_0, traits);
                let ref mut fresh17 = *aliases.offset(i as isize);
                *fresh17 = trait_0;
                if !zend_hash_exists(
                    &raw mut (*trait_0).function_table,
                    lcname as *mut zend_string,
                ) {
                    zend_error_noreturn(
                        E_COMPILE_ERROR,
                        b"An alias was defined for %s::%s but this method does not exist\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*cur_method_ref).method_name).val as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                trait_0 = ::core::ptr::null_mut::<zend_class_entry>();
                j = 0 as size_t;
                while j < (*ce).num_traits as size_t {
                    if !(*traits.offset(j as isize)).is_null() {
                        if zend_hash_exists(
                            &raw mut (**traits.offset(j as isize)).function_table,
                            lcname as *mut zend_string,
                        ) {
                            if crate::zend_type_core::ptr_is_absent(trait_0.is_null()) {
                                trait_0 = *traits.offset(j as isize);
                            } else {
                                zend_error_noreturn(
                                    E_COMPILE_ERROR,
                                    b"An alias was defined for method %s(), which exists in both %s and %s. Use %s::%s or %s::%s to resolve the ambiguity\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*(*cur_method_ref).method_name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(**traits.offset(j as isize)).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*cur_method_ref).method_name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*(**traits.offset(j as isize)).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*(*cur_method_ref).method_name).val
                                        as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
                if crate::zend_type_core::ptr_is_absent(trait_0.is_null()) {
                    if crate::zend_type_core::ptr_is_present((*cur_alias).alias.is_null()) {
                        zend_error_noreturn(
                            E_COMPILE_ERROR,
                            b"An alias (%s) was defined for method %s(), but this method does not exist\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*cur_alias).alias).val
                                as *mut ::core::ffi::c_char,
                            &raw mut (*(*cur_alias).trait_method.method_name).val
                                as *mut ::core::ffi::c_char,
                        );
                    } else {
                        zend_error_noreturn(
                            E_COMPILE_ERROR,
                            b"The modifiers of the trait method %s() are changed, but this method does not exist. Error\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*cur_alias).trait_method.method_name).val
                                as *mut ::core::ffi::c_char,
                        );
                    }
                }
                let ref mut fresh18 = *aliases.offset(i as isize);
                *fresh18 = trait_0;
            }
            zend_string_release_ex(lcname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            i = i.wrapping_add(1);
        }
    }
    *exclude_tables_ptr = exclude_tables;
    *aliases_ptr = aliases;
}
unsafe extern "C" fn zend_do_traits_method_binding(
    mut ce: *mut zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
    mut exclude_tables: *mut *mut HashTable,
    mut aliases: *mut *mut zend_class_entry,
    mut verify_abstract: bool,
    mut contains_abstract_methods: *mut bool,
) {
    let mut i: uint32_t = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fn_0: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if crate::zend_type_core::ptr_is_present(exclude_tables.is_null()) {
        i = 0 as uint32_t;
        while i < (*ce).num_traits {
            if !(*traits.offset(i as isize)).is_null() {
                let mut __ht: *const HashTable =
                    &raw mut (**traits.offset(i as isize)).function_table;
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
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        key = (*_p).key as *mut zend_string;
                        fn_0 = (*_z).value.ptr as *mut zend_function;
                        let mut is_abstract: bool =
                            crate::zend_type_core::flags_any_set((*fn_0).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t);
                        *contains_abstract_methods = (*contains_abstract_methods
                            as ::core::ffi::c_int
                            | is_abstract as ::core::ffi::c_int) != 0;
                        if !(verify_abstract as ::core::ffi::c_int
                            != is_abstract as ::core::ffi::c_int)
                        {
                            zend_traits_copy_functions(
                                key,
                                fn_0,
                                ce,
                                *exclude_tables.offset(i as isize),
                                aliases,
                            );
                        }
                    }
                    _p = _p.offset(1);
                }
                if !(*exclude_tables.offset(i as isize)).is_null() {
                    zend_hash_destroy(*exclude_tables.offset(i as isize));
                    if 0 != 0 {
                        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                            _efree_8(*exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void);
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                            _efree_16(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                            _efree_24(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                            _efree_32(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                            _efree_40(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                            _efree_48(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                            _efree_56(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                            _efree_64(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                            _efree_80(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                            _efree_96(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                            _efree_112(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                            _efree_128(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                            _efree_160(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                            _efree_192(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                            _efree_224(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                            _efree_256(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                            _efree_320(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                            _efree_384(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                            _efree_448(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                            _efree_512(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                            _efree_640(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                            _efree_768(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                            _efree_896(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                            _efree_1024(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                            _efree_1280(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                            _efree_1536(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                            _efree_1792(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                            _efree_2048(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                            _efree_2560(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                            _efree_3072(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void
                            );
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _efree_large(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<HashTable>() as size_t,
                            );
                        } else {
                            _efree_huge(
                                *exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<HashTable>() as size_t,
                            );
                        }
                    } else {
                        _efree(*exclude_tables.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    let ref mut fresh14 = *exclude_tables.offset(i as isize);
                    *fresh14 = ::core::ptr::null_mut::<HashTable>();
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0 as uint32_t;
        while i < (*ce).num_traits {
            if !(*traits.offset(i as isize)).is_null() {
                let mut __ht_0: *const HashTable =
                    &raw mut (**traits.offset(i as isize)).function_table;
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
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        key = (*_p_0).key as *mut zend_string;
                        fn_0 = (*_z_0).value.ptr as *mut zend_function;
                        let mut is_abstract_0: bool =
                            crate::zend_type_core::flags_any_set((*fn_0).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t);
                        *contains_abstract_methods = (*contains_abstract_methods
                            as ::core::ffi::c_int
                            | is_abstract_0 as ::core::ffi::c_int) != 0;
                        if !(verify_abstract as ::core::ffi::c_int
                            != is_abstract_0 as ::core::ffi::c_int)
                        {
                            zend_traits_copy_functions(
                                key,
                                fn_0,
                                ce,
                                ::core::ptr::null_mut::<HashTable>(),
                                aliases,
                            );
                        }
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
            i = i.wrapping_add(1);
        }
    };
}
unsafe extern "C" fn find_first_constant_definition(
    mut ce: *const zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
    mut current_trait: size_t,
    mut constant_name: *mut zend_string,
    mut colliding_ce: *const zend_class_entry,
) -> *const zend_class_entry {
    if colliding_ce == ce {
        let mut i: size_t = 0 as size_t;
        while i < current_trait {
            if !(*traits.offset(i as isize)).is_null()
                && zend_hash_exists(
                    &raw mut (**traits.offset(i as isize)).constants_table,
                    constant_name as *mut zend_string,
                ) as ::core::ffi::c_int
                    != 0
            {
                return *traits.offset(i as isize);
            }
            i = i.wrapping_add(1);
        }
    }
    return colliding_ce;
}
unsafe extern "C" fn emit_incompatible_trait_constant_error(
    mut ce: *const zend_class_entry,
    mut existing_constant: *const zend_class_constant,
    mut trait_constant: *const zend_class_constant,
    mut name: *mut zend_string,
    mut traits: *mut *mut zend_class_entry,
    mut current_trait: size_t,
) {
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"%s and %s define the same constant (%s) in the composition of %s. However, the definition differs and is considered incompatible. Class was composed\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(find_first_constant_definition
            as unsafe extern "C" fn(
                *const zend_class_entry,
                *mut *mut zend_class_entry,
                size_t,
                *mut zend_string,
                *const zend_class_entry,
            ) -> *const zend_class_entry)(
            ce,
            traits,
            current_trait,
            name,
            (*existing_constant).ce,
        ))
            .name)
            .val as *mut ::core::ffi::c_char,
        &raw mut (*(*(*trait_constant).ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn emit_trait_constant_enum_case_conflict_error(
    mut ce: *const zend_class_entry,
    mut trait_constant: *const zend_class_constant,
    mut name: *mut zend_string,
) {
    zend_error_noreturn(
        E_COMPILE_ERROR,
        b"Cannot use trait %s, because %s::%s conflicts with enum case %s::%s\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*trait_constant).ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*(*trait_constant).ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn do_trait_constant_check(
    mut ce: *mut zend_class_entry,
    mut trait_constant: *mut zend_class_constant,
    mut name: *mut zend_string,
    mut traits: *mut *mut zend_class_entry,
    mut current_trait: size_t,
) -> bool {
    let mut flags_mask: uint32_t = (ZEND_ACC_PPP_MASK | ZEND_ACC_FINAL) as uint32_t;
    let mut zv: *mut zval =
        zend_hash_find_known_hash(&raw mut (*ce).constants_table, name) as *mut zval;
    if crate::zend_type_core::ptr_is_absent(zv.is_null()) {
        return true_0 != 0;
    }
    let mut existing_constant: *mut zend_class_constant =
        (*zv).value.ptr as *mut zend_class_constant;
    if ((*existing_constant).value.u2.constant_flags
        & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        emit_trait_constant_enum_case_conflict_error(ce, trait_constant, name);
        return false_0 != 0;
    }
    if (*trait_constant).value.u2.constant_flags & flags_mask
        != (*existing_constant).value.u2.constant_flags & flags_mask
    {
        emit_incompatible_trait_constant_error(
            ce,
            existing_constant,
            trait_constant,
            name,
            traits,
            current_trait,
        );
        return false_0 != 0;
    }
    if ((*trait_constant).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
        as ::core::ffi::c_int
        != ((*existing_constant).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t)
            as ::core::ffi::c_int
    {
        emit_incompatible_trait_constant_error(
            ce,
            existing_constant,
            trait_constant,
            name,
            traits,
            current_trait,
        );
        return false_0 != 0;
    } else if (*trait_constant).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
        let mut status1: inheritance_status = zend_perform_covariant_type_check(
            ce,
            (*existing_constant).type_0,
            *traits.offset(current_trait as isize),
            (*trait_constant).type_0,
        );
        let mut status2: inheritance_status = zend_perform_covariant_type_check(
            *traits.offset(current_trait as isize),
            (*trait_constant).type_0,
            ce,
            (*existing_constant).type_0,
        );
        if status1 as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
            || status2 as ::core::ffi::c_int == INHERITANCE_ERROR as ::core::ffi::c_int
        {
            emit_incompatible_trait_constant_error(
                ce,
                existing_constant,
                trait_constant,
                name,
                traits,
                current_trait,
            );
            return false_0 != 0;
        }
    }
    if !check_trait_property_or_constant_value_compatibility(
        ce,
        &raw mut (*trait_constant).value,
        &raw mut (*existing_constant).value,
    ) {
        emit_incompatible_trait_constant_error(
            ce,
            existing_constant,
            trait_constant,
            name,
            traits,
            current_trait,
        );
        return false_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn zend_do_traits_constant_binding(
    mut ce: *mut zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*ce).num_traits {
        let mut constant_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut constant: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        if !(*traits.offset(i as isize)).is_null() {
            let mut __ht: *const HashTable = &raw mut (**traits.offset(i as isize)).constants_table;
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
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    constant_name = (*_p).key as *mut zend_string;
                    constant = (*_z).value.ptr as *mut zend_class_constant;
                    if do_trait_constant_check(ce, constant, constant_name, traits, i as size_t) {
                        let mut ct: *mut zend_class_constant =
                            ::core::ptr::null_mut::<zend_class_constant>();
                        ct = zend_arena_alloc(
                            &raw mut compiler_globals.arena,
                            ::core::mem::size_of::<zend_class_constant>() as size_t,
                        ) as *mut zend_class_constant;
                        memcpy(
                            ct as *mut ::core::ffi::c_void,
                            constant as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_class_constant>() as size_t,
                        );
                        constant = ct;
                        if zval_get_type(&raw mut (*constant).value) as ::core::ffi::c_int
                            == IS_CONSTANT_AST
                        {
                            (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
                            (*ce).ce_flags |= ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
                        }
                        (*constant).ce = ce;
                        let mut _pz: *mut zval = &raw mut (*constant).value;
                        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                            zval_addref_p(_pz as *mut zval);
                        }
                        (*constant).doc_comment = (if crate::zend_type_core::ptr_is_present((*constant).doc_comment.is_null()) {
                            zend_string_copy((*constant).doc_comment as *mut zend_string)
                        } else {
                            ::core::ptr::null_mut::<zend_string>()
                        }) as *mut zend_string;
                        zend_type_copy_ctor(&raw mut (*constant).type_0, true_0 != 0, false_0 != 0);
                        if crate::zend_type_core::ptr_is_present((*constant).attributes.is_null())
                            && crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*constant).attributes).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t)
                        {
                            zend_gc_addref(&raw mut (*(*constant).attributes).gc);
                        }
                        zend_hash_update_ptr(
                            &raw mut (*ce).constants_table,
                            constant_name as *mut zend_string,
                            constant as *mut ::core::ffi::c_void,
                        );
                    }
                }
                _p = _p.offset(1);
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn find_first_property_definition(
    mut ce: *const zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
    mut current_trait: size_t,
    mut prop_name: *mut zend_string,
    mut colliding_ce: *const zend_class_entry,
) -> *const zend_class_entry {
    if colliding_ce == ce {
        let mut i: size_t = 0 as size_t;
        while i < current_trait {
            if !(*traits.offset(i as isize)).is_null()
                && zend_hash_exists(
                    &raw mut (**traits.offset(i as isize)).properties_info,
                    prop_name as *mut zend_string,
                ) as ::core::ffi::c_int
                    != 0
            {
                return *traits.offset(i as isize);
            }
            i = i.wrapping_add(1);
        }
    }
    return colliding_ce;
}
unsafe extern "C" fn zend_do_traits_property_binding(
    mut ce: *mut zend_class_entry,
    mut traits: *mut *mut zend_class_entry,
) {
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut colliding_prop: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    let mut prop_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut prop_value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*ce).num_traits {
        if !(*traits.offset(i as isize)).is_null() {
            let mut __ht: *const HashTable = &raw mut (**traits.offset(i as isize)).properties_info;
            let mut _p: *mut Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end: *const Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset((*__ht).nNumUsed as isize);
            let mut current_block_82: u64;
            while _p != _end as *mut Bucket {
                let mut _z: *mut zval = &raw mut (*_p).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    prop_name = (*_p).key as *mut zend_string;
                    property_info = (*_z).value.ptr as *mut zend_property_info;
                    let mut flags: uint32_t = (*property_info).flags;
                    if flags
                        & (ZEND_ACC_READONLY | ZEND_ACC_PPP_MASK | ZEND_ACC_PPP_SET_MASK)
                            as uint32_t
                        == (ZEND_ACC_READONLY | ZEND_ACC_PUBLIC) as uint32_t
                    {
                        flags |= ZEND_ACC_PUBLIC_SET as uint32_t;
                    }
                    colliding_prop = zend_hash_find_ptr(
                        &raw mut (*ce).properties_info,
                        prop_name as *mut zend_string,
                    ) as *const zend_property_info;
                    if crate::zend_type_core::ptr_is_present(colliding_prop.is_null()) {
                        if crate::zend_type_core::flags_any_set((*colliding_prop).flags, ZEND_ACC_PRIVATE as uint32_t)
                            && (*colliding_prop).ce != ce
                        {
                            zend_hash_del(
                                &raw mut (*ce).properties_info,
                                prop_name as *mut zend_string,
                            );
                            flags |= ZEND_ACC_CHANGED as uint32_t;
                            current_block_82 = 12997042908615822766;
                        } else {
                            let mut is_compatible: bool = false_0 != 0;
                            let mut flags_mask: uint32_t =
                                (ZEND_ACC_PPP_MASK | ZEND_ACC_STATIC | ZEND_ACC_READONLY)
                                    as uint32_t;
                            if crate::zend_type_core::ptr_is_present((*colliding_prop).hooks.is_null())
                                || crate::zend_type_core::ptr_is_present((*property_info).hooks.is_null())
                            {
                                zend_error_noreturn(
                                    E_COMPILE_ERROR,
                                    b"%s and %s define the same hooked property ($%s) in the composition of %s. Conflict resolution between hooked properties is currently not supported. Class was composed\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*(*(find_first_property_definition
                                        as unsafe extern "C" fn(
                                            *const zend_class_entry,
                                            *mut *mut zend_class_entry,
                                            size_t,
                                            *mut zend_string,
                                            *const zend_class_entry,
                                        ) -> *const zend_class_entry)(
                                        ce,
                                        traits,
                                        i as size_t,
                                        prop_name,
                                        (*colliding_prop).ce,
                                    ))
                                        .name)
                                        .val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*(*property_info).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                );
                            }
                            if (*colliding_prop).flags & flags_mask == flags & flags_mask
                                && verify_property_type_compatibility(
                                    property_info,
                                    colliding_prop,
                                    PROP_INVARIANT,
                                    false_0 != 0,
                                    false_0 != 0,
                                ) as ::core::ffi::c_int
                                    == INHERITANCE_SUCCESS as ::core::ffi::c_int
                            {
                                let mut op1: *mut zval = ::core::ptr::null_mut::<zval>();
                                let mut op2: *mut zval = ::core::ptr::null_mut::<zval>();
                                if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_STATIC as uint32_t) {
                                    op1 = (*ce)
                                        .default_static_members_table
                                        .offset((*colliding_prop).offset as isize)
                                        as *mut zval
                                        as *mut zval;
                                    op2 = (**traits.offset(i as isize))
                                        .default_static_members_table
                                        .offset((*property_info).offset as isize)
                                        as *mut zval
                                        as *mut zval;
                                    if zval_get_type(op1) as ::core::ffi::c_int == IS_INDIRECT {
                                        op1 = (*op1).value.zv as *mut zval;
                                    }
                                    if zval_get_type(op2) as ::core::ffi::c_int == IS_INDIRECT {
                                        op2 = (*op2).value.zv as *mut zval;
                                    }
                                } else {
                                    op1 = (*ce).default_properties_table.offset(
                                        ((*colliding_prop).offset.wrapping_sub(
                                            (40 as usize).wrapping_add(
                                                (::core::mem::size_of::<zval>() as usize)
                                                    .wrapping_mul(0 as usize),
                                            )
                                                as uint32_t,
                                        ) as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            as isize,
                                    ) as *mut zval
                                        as *mut zval;
                                    op2 = (**traits.offset(i as isize))
                                        .default_properties_table
                                        .offset(
                                            ((*property_info).offset.wrapping_sub(
                                                (40 as usize).wrapping_add(
                                                    (::core::mem::size_of::<zval>() as usize)
                                                        .wrapping_mul(0 as usize),
                                                )
                                                    as uint32_t,
                                            ) as usize)
                                                .wrapping_div(
                                                    ::core::mem::size_of::<zval>() as usize
                                                )
                                                as isize,
                                        ) as *mut zval
                                        as *mut zval;
                                }
                                is_compatible =
                                    check_trait_property_or_constant_value_compatibility(
                                        ce, op1, op2,
                                    );
                            }
                            if !is_compatible {
                                zend_error_noreturn(
                                    E_COMPILE_ERROR,
                                    b"%s and %s define the same property ($%s) in the composition of %s. However, the definition differs and is considered incompatible. Class was composed\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*(*(find_first_property_definition
                                        as unsafe extern "C" fn(
                                            *const zend_class_entry,
                                            *mut *mut zend_class_entry,
                                            size_t,
                                            *mut zend_string,
                                            *const zend_class_entry,
                                        ) -> *const zend_class_entry)(
                                        ce,
                                        traits,
                                        i as size_t,
                                        prop_name,
                                        (*colliding_prop).ce,
                                    ))
                                        .name)
                                        .val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*(*property_info).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                );
                            }
                            current_block_82 = 6937071982253665452;
                        }
                    } else {
                        current_block_82 = 12997042908615822766;
                    }
                    match current_block_82 {
                        6937071982253665452 => {}
                        _ => {
                            if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_READONLY_CLASS as uint32_t)
                                && crate::zend_type_core::flags_are_clear((*property_info).flags, ZEND_ACC_READONLY as uint32_t)
                            {
                                zend_error_noreturn(
                                    E_COMPILE_ERROR,
                                    b"Readonly class %s cannot use trait with a non-readonly property %s::$%s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(*(*property_info).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
                                );
                            }
                            let mut tmp_prop_value: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            if crate::zend_type_core::flags_are_clear(flags, ZEND_ACC_VIRTUAL as uint32_t) {
                                if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_STATIC as uint32_t) {
                                    prop_value = (**traits.offset(i as isize))
                                        .default_static_members_table
                                        .offset((*property_info).offset as isize)
                                        as *mut zval
                                        as *mut zval;
                                } else {
                                    prop_value = (**traits.offset(i as isize))
                                        .default_properties_table
                                        .offset(
                                            ((*property_info).offset.wrapping_sub(
                                                (40 as usize).wrapping_add(
                                                    (::core::mem::size_of::<zval>() as usize)
                                                        .wrapping_mul(0 as usize),
                                                )
                                                    as uint32_t,
                                            ) as usize)
                                                .wrapping_div(
                                                    ::core::mem::size_of::<zval>() as usize
                                                )
                                                as isize,
                                        )
                                        as *mut zval
                                        as *mut zval;
                                }
                                let mut _pz: *mut zval = prop_value;
                                if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                                    != 0 as ::core::ffi::c_int
                                {
                                    zval_addref_p(_pz as *mut zval);
                                }
                            } else {
                                prop_value = &raw mut tmp_prop_value;
                                tmp_prop_value.u1.type_info = IS_UNDEF as uint32_t;
                            }
                            let mut doc_comment: *mut zend_string =
                                if crate::zend_type_core::ptr_is_present((*property_info).doc_comment.is_null()) {
                                    zend_string_copy(
                                        (*property_info).doc_comment as *mut zend_string,
                                    ) as *mut zend_string
                                } else {
                                    ::core::ptr::null_mut::<zend_string>()
                                };
                            let mut type_0: zend_type = (*property_info).type_0;
                            zend_type_copy_ctor(&raw mut type_0, true_0 != 0, false_0 != 0);
                            let mut new_prop: *mut zend_property_info = zend_declare_typed_property(
                                ce,
                                prop_name,
                                prop_value,
                                flags as ::core::ffi::c_int,
                                doc_comment,
                                type_0,
                            );
                            if crate::zend_type_core::ptr_is_present((*property_info).attributes.is_null()) {
                                (*new_prop).attributes = (*property_info).attributes;
                                if crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*new_prop).attributes).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t)
                                {
                                    zend_gc_addref(&raw mut (*(*new_prop).attributes).gc);
                                }
                            }
                            if crate::zend_type_core::ptr_is_present((*property_info).hooks.is_null()) {
                                (*new_prop).hooks = zend_arena_alloc(
                                    &raw mut compiler_globals.arena,
                                    ZEND_PROPERTY_HOOK_STRUCT_SIZE,
                                )
                                    as *mut *mut zend_function;
                                let mut hooks: *mut *mut zend_function = (*new_prop).hooks;
                                memcpy(
                                    hooks as *mut ::core::ffi::c_void,
                                    (*property_info).hooks as *const ::core::ffi::c_void,
                                    ZEND_PROPERTY_HOOK_STRUCT_SIZE,
                                );
                                let mut j: uint32_t = 0 as uint32_t;
                                while j < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                    if !(*hooks.offset(j as isize)).is_null() {
                                        let mut old_fn: *mut zend_function =
                                            *hooks.offset(j as isize);
                                        let mut new_fn: *mut zend_function = zend_arena_alloc(
                                            &raw mut compiler_globals.arena,
                                            ::core::mem::size_of::<zend_op_array>() as size_t,
                                        )
                                            as *mut zend_function;
                                        memcpy(
                                            new_fn as *mut ::core::ffi::c_void,
                                            old_fn as *const ::core::ffi::c_void,
                                            ::core::mem::size_of::<zend_op_array>() as size_t,
                                        );
                                        (*new_fn).op_array.fn_flags &=
                                            !ZEND_ACC_IMMUTABLE as uint32_t;
                                        (*new_fn).common.fn_flags |=
                                            ZEND_ACC_TRAIT_CLONE as uint32_t;
                                        (*new_fn).common.prop_info = new_prop;
                                        function_add_ref(new_fn);
                                        zend_fixup_trait_method(new_fn, ce);
                                        let ref mut fresh15 = *hooks.offset(j as isize);
                                        *fresh15 = new_fn;
                                    }
                                    j = j.wrapping_add(1);
                                }
                                (*ce).num_hooked_props = (*ce).num_hooked_props.wrapping_add(1);
                            }
                        }
                    }
                }
                _p = _p.offset(1);
            }
        }
        i = i.wrapping_add(1);
    }
}
pub const MAX_ABSTRACT_INFO_CNT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
unsafe extern "C" fn zend_verify_abstract_class_function(
    mut fn_0: *const zend_function,
    mut ai: *mut zend_abstract_info,
) {
    if (*ai).cnt < MAX_ABSTRACT_INFO_CNT {
        (*ai).afn[(*ai).cnt as usize] = fn_0;
    }
    (*ai).cnt += 1;
}
#[no_mangle]
pub unsafe extern "C" fn zend_verify_abstract_class(mut ce: *mut zend_class_entry) {
    let mut func: *const zend_function = ::core::ptr::null::<zend_function>();
    let mut ai: zend_abstract_info = _zend_abstract_info {
        afn: [::core::ptr::null::<zend_function>(); 4],
        cnt: 0,
    };
    let mut is_explicit_abstract: bool =
        crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_EXPLICIT_ABSTRACT_CLASS as uint32_t);
    let mut can_be_abstract: bool =
        (*ce).ce_flags & (ZEND_ACC_ENUM | ZEND_ACC_ANON_CLASS) as uint32_t == 0 as uint32_t;
    memset(
        &raw mut ai as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_abstract_info>() as size_t,
    );
    let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            func = (*_z).value.ptr as *const zend_function;
            if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
                if !is_explicit_abstract
                    || crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_PRIVATE as uint32_t)
                {
                    zend_verify_abstract_class_function(func, &raw mut ai);
                }
            }
        }
        _p = _p.offset(1);
    }
    if !is_explicit_abstract {
        let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
        let mut __ht_0: *const HashTable = &raw mut (*ce).properties_info;
        let mut _count: uint32_t = (*__ht_0).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while crate::zend_type_core::value_is_positive(_count) {
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                prop_info = (*_z_0).value.ptr as *const zend_property_info;
                if crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) {
                    let mut i: uint32_t = 0 as uint32_t;
                    while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                        let mut fn_0: *const zend_function = *(*prop_info).hooks.offset(i as isize);
                        if crate::zend_type_core::ptr_is_present(fn_0.is_null())
                            && crate::zend_type_core::flags_any_set((*fn_0).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
                        {
                            zend_verify_abstract_class_function(fn_0, &raw mut ai);
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if crate::zend_type_core::value_is_nonzero(ai.cnt) {
        if !is_explicit_abstract && crate::zend_type_core::value_is_nonzero(can_be_abstract as ::core::ffi::c_int) {
            zend_error_noreturn(
                E_ERROR,
                b"%s %s contains %d abstract method%s and must therefore be declared abstract or implement the remaining method%s (%s%s%s%s%s%s%s%s%s%s%s%s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_get_object_type_uc(ce),
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                ai.cnt,
                if ai.cnt > 1 as ::core::ffi::c_int {
                    b"s\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if ai.cnt > 1 as ::core::ffi::c_int {
                    b"s\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[0 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(0 as ::core::ffi::c_int as isize))
                            .common
                            .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(0 as ::core::ffi::c_int as isize))
                        .common
                        .function_name)
                        .val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                    && !ai
                        .afn[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[1 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(1 as ::core::ffi::c_int as isize))
                            .common
                            .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(1 as ::core::ffi::c_int as isize))
                        .common
                        .function_name)
                        .val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                    && !ai
                        .afn[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[2 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(2 as ::core::ffi::c_int as isize))
                            .common
                            .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(2 as ::core::ffi::c_int as isize))
                        .common
                        .function_name)
                        .val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                    && !ai
                        .afn[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                            as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else {
            zend_error_noreturn(
                E_ERROR,
                b"%s %s must implement %d abstract method%s (%s%s%s%s%s%s%s%s%s%s%s%s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_get_object_type_uc(ce),
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                ai.cnt,
                if ai.cnt > 1 as ::core::ffi::c_int {
                    b"s\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[0 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .common
                        .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(0 as ::core::ffi::c_int as isize))
                    .common
                    .function_name)
                        .val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                    && !ai.afn[(0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[0 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[1 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(1 as ::core::ffi::c_int as isize))
                        .common
                        .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(1 as ::core::ffi::c_int as isize))
                    .common
                    .function_name)
                        .val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                    && !ai.afn[(1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[1 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                        && !(*ai.afn[2 as ::core::ffi::c_int as usize])
                            .common
                            .scope
                            .is_null()
                    {
                        &raw mut (*(*(**(&raw mut ai.afn as *mut *const zend_function)
                            .offset(2 as ::core::ffi::c_int as isize))
                        .common
                        .scope)
                            .name)
                            .val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null() {
                    &raw mut (*(**(&raw mut ai.afn as *mut *const zend_function)
                        .offset(2 as ::core::ffi::c_int as isize))
                    .common
                    .function_name)
                        .val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                    && !ai.afn[(2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize]
                        .is_null()
                {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else if !ai.afn[2 as ::core::ffi::c_int as usize].is_null()
                    && ai.cnt > MAX_ABSTRACT_INFO_CNT
                {
                    b", ...\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    } else {
        (*ce).ce_flags &= !ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
    };
}
unsafe extern "C" fn variance_obligation_dtor(mut zv: *mut zval) {
    _efree((*zv).value.ptr);
}
unsafe extern "C" fn variance_obligation_ht_dtor(mut zv: *mut zval) {
    zend_hash_destroy((*zv).value.ptr as *mut HashTable);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072((*zv).value.ptr);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _efree_large(
                (*zv).value.ptr,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                (*zv).value.ptr,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree((*zv).value.ptr);
    };
}
unsafe extern "C" fn get_or_init_obligations_for_class(
    mut ce: *mut zend_class_entry,
) -> *mut HashTable {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key: zend_ulong = 0;
    if crate::zend_type_core::ptr_is_absent(compiler_globals.delayed_variance_obligations.is_null()) {
        compiler_globals.delayed_variance_obligations = (if 0 != 0 {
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
            compiler_globals.delayed_variance_obligations,
            0 as uint32_t,
            Some(variance_obligation_ht_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    key = ce as uintptr_t as zend_ulong;
    ht = zend_hash_index_find_ptr(compiler_globals.delayed_variance_obligations, key)
        as *mut HashTable;
    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
        return ht;
    }
    ht = (if 0 != 0 {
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
        ht,
        0 as uint32_t,
        Some(variance_obligation_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_index_add_new_ptr(
        compiler_globals.delayed_variance_obligations,
        key,
        ht as *mut ::core::ffi::c_void,
    );
    (*ce).ce_flags |= ZEND_ACC_UNRESOLVED_VARIANCE as uint32_t;
    return ht;
}
unsafe extern "C" fn add_dependency_obligation(
    mut ce: *mut zend_class_entry,
    mut dependency_ce: *mut zend_class_entry,
) {
    let mut obligations: *mut HashTable = get_or_init_obligations_for_class(ce);
    let mut obligation: *mut variance_obligation = (if 0 != 0 {
        if ::core::mem::size_of::<variance_obligation>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<variance_obligation>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<variance_obligation>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<variance_obligation>() as size_t)
    }) as *mut variance_obligation;
    (*obligation).type_0 = OBLIGATION_DEPENDENCY;
    (*obligation).c2rust_unnamed.dependency_ce = dependency_ce;
    zend_hash_next_index_insert_ptr(obligations, obligation as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_compatibility_obligation(
    mut ce: *mut zend_class_entry,
    mut child_fn: *const zend_function,
    mut child_scope: *mut zend_class_entry,
    mut parent_fn: *const zend_function,
    mut parent_scope: *mut zend_class_entry,
) {
    let mut obligations: *mut HashTable = get_or_init_obligations_for_class(ce);
    let mut obligation: *mut variance_obligation = (if 0 != 0 {
        if ::core::mem::size_of::<variance_obligation>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<variance_obligation>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<variance_obligation>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<variance_obligation>() as size_t)
    }) as *mut variance_obligation;
    (*obligation).type_0 = OBLIGATION_COMPATIBILITY;
    if (*child_fn).common.type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        memcpy(
            &raw mut (*obligation).c2rust_unnamed.c2rust_unnamed.child_fn
                as *mut ::core::ffi::c_void,
            child_fn as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
    } else {
        memcpy(
            &raw mut (*obligation).c2rust_unnamed.c2rust_unnamed.child_fn
                as *mut ::core::ffi::c_void,
            child_fn as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
    }
    if (*parent_fn).common.type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        memcpy(
            &raw mut (*obligation).c2rust_unnamed.c2rust_unnamed.parent_fn
                as *mut ::core::ffi::c_void,
            parent_fn as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
    } else {
        memcpy(
            &raw mut (*obligation).c2rust_unnamed.c2rust_unnamed.parent_fn
                as *mut ::core::ffi::c_void,
            parent_fn as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
    }
    (*obligation).c2rust_unnamed.c2rust_unnamed.child_scope = child_scope;
    (*obligation).c2rust_unnamed.c2rust_unnamed.parent_scope = parent_scope;
    zend_hash_next_index_insert_ptr(obligations, obligation as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_property_compatibility_obligation(
    mut ce: *mut zend_class_entry,
    mut child_prop: *const zend_property_info,
    mut parent_prop: *const zend_property_info,
    mut variance: prop_variance,
) {
    let mut obligations: *mut HashTable = get_or_init_obligations_for_class(ce);
    let mut obligation: *mut variance_obligation = (if 0 != 0 {
        if ::core::mem::size_of::<variance_obligation>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<variance_obligation>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<variance_obligation>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<variance_obligation>() as size_t)
    }) as *mut variance_obligation;
    (*obligation).type_0 = OBLIGATION_PROPERTY_COMPATIBILITY;
    (*obligation).c2rust_unnamed.c2rust_unnamed_0.child_prop = child_prop;
    (*obligation).c2rust_unnamed.c2rust_unnamed_0.parent_prop = parent_prop;
    (*obligation).c2rust_unnamed.c2rust_unnamed_0.variance = variance;
    zend_hash_next_index_insert_ptr(obligations, obligation as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_class_constant_compatibility_obligation(
    mut ce: *mut zend_class_entry,
    mut child_const: *const zend_class_constant,
    mut parent_const: *const zend_class_constant,
    mut const_name: *const zend_string,
) {
    let mut obligations: *mut HashTable = get_or_init_obligations_for_class(ce);
    let mut obligation: *mut variance_obligation = (if 0 != 0 {
        if ::core::mem::size_of::<variance_obligation>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<variance_obligation>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<variance_obligation>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<variance_obligation>() as size_t)
    }) as *mut variance_obligation;
    (*obligation).type_0 = OBLIGATION_CLASS_CONSTANT_COMPATIBILITY;
    (*obligation).c2rust_unnamed.c2rust_unnamed_1.const_name = const_name;
    (*obligation).c2rust_unnamed.c2rust_unnamed_1.child_const = child_const;
    (*obligation).c2rust_unnamed.c2rust_unnamed_1.parent_const = parent_const;
    zend_hash_next_index_insert_ptr(obligations, obligation as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn add_property_hook_obligation(
    mut ce: *mut zend_class_entry,
    mut hooked_prop: *const zend_property_info,
    mut hook_func: *const zend_function,
) {
    let mut obligations: *mut HashTable = get_or_init_obligations_for_class(ce);
    let mut obligation: *mut variance_obligation = (if 0 != 0 {
        if ::core::mem::size_of::<variance_obligation>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<variance_obligation>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<variance_obligation>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<variance_obligation>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<variance_obligation>() as size_t)
    }) as *mut variance_obligation;
    (*obligation).type_0 = OBLIGATION_PROPERTY_HOOK;
    (*obligation).c2rust_unnamed.c2rust_unnamed_2.hooked_prop = hooked_prop;
    (*obligation).c2rust_unnamed.c2rust_unnamed_2.hook_func = hook_func;
    zend_hash_next_index_insert_ptr(obligations, obligation as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn check_variance_obligation(mut obligation: *const variance_obligation) {
    if (*obligation).type_0 as ::core::ffi::c_uint
        == OBLIGATION_DEPENDENCY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut dependency_ce: *mut zend_class_entry = (*obligation).c2rust_unnamed.dependency_ce;
        if crate::zend_type_core::flags_any_set((*dependency_ce).ce_flags, ZEND_ACC_UNRESOLVED_VARIANCE as uint32_t) {
            let mut orig_linking_class: *mut zend_class_entry =
                compiler_globals.current_linking_class;
            compiler_globals.current_linking_class =
                if crate::zend_type_core::flags_any_set((*dependency_ce).ce_flags, ZEND_ACC_CACHEABLE as uint32_t) {
                    dependency_ce
                } else {
                    ::core::ptr::null_mut::<zend_class_entry>()
                };
            resolve_delayed_variance_obligations(dependency_ce);
            compiler_globals.current_linking_class = orig_linking_class;
        }
    } else if (*obligation).type_0 as ::core::ffi::c_uint
        == OBLIGATION_COMPATIBILITY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut status: inheritance_status = zend_do_perform_implementation_check(
            &raw const (*obligation).c2rust_unnamed.c2rust_unnamed.child_fn,
            (*obligation).c2rust_unnamed.c2rust_unnamed.child_scope,
            &raw const (*obligation).c2rust_unnamed.c2rust_unnamed.parent_fn,
            (*obligation).c2rust_unnamed.c2rust_unnamed.parent_scope,
        );
        if (status as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            emit_incompatible_method_error(
                &raw const (*obligation).c2rust_unnamed.c2rust_unnamed.child_fn,
                (*obligation).c2rust_unnamed.c2rust_unnamed.child_scope,
                &raw const (*obligation).c2rust_unnamed.c2rust_unnamed.parent_fn,
                (*obligation).c2rust_unnamed.c2rust_unnamed.parent_scope,
                status,
            );
        }
    } else if (*obligation).type_0 as ::core::ffi::c_uint
        == OBLIGATION_PROPERTY_COMPATIBILITY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        verify_property_type_compatibility(
            (*obligation).c2rust_unnamed.c2rust_unnamed_0.parent_prop,
            (*obligation).c2rust_unnamed.c2rust_unnamed_0.child_prop,
            (*obligation).c2rust_unnamed.c2rust_unnamed_0.variance,
            true_0 != 0,
            true_0 != 0,
        );
    } else if (*obligation).type_0 as ::core::ffi::c_uint
        == OBLIGATION_CLASS_CONSTANT_COMPATIBILITY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut status_0: inheritance_status = class_constant_types_compatible(
            (*obligation).c2rust_unnamed.c2rust_unnamed_1.parent_const,
            (*obligation).c2rust_unnamed.c2rust_unnamed_1.child_const,
        );
        if status_0 as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int {
            emit_incompatible_class_constant_error(
                (*obligation).c2rust_unnamed.c2rust_unnamed_1.child_const,
                (*obligation).c2rust_unnamed.c2rust_unnamed_1.parent_const,
                (*obligation).c2rust_unnamed.c2rust_unnamed_1.const_name,
            );
        }
    } else if (*obligation).type_0 as ::core::ffi::c_uint
        == OBLIGATION_PROPERTY_HOOK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut status_1: inheritance_status = zend_verify_property_hook_variance(
            (*obligation).c2rust_unnamed.c2rust_unnamed_2.hooked_prop,
            (*obligation).c2rust_unnamed.c2rust_unnamed_2.hook_func,
        ) as inheritance_status;
        if status_1 as ::core::ffi::c_int != INHERITANCE_SUCCESS as ::core::ffi::c_int {
            zend_hooked_property_variance_error(
                (*obligation).c2rust_unnamed.c2rust_unnamed_2.hooked_prop,
            );
        }
    } else {
        unreachable!();
    };
}
unsafe extern "C" fn load_delayed_classes(mut ce: *const zend_class_entry) {
    let mut delayed_autoloads: *mut HashTable = compiler_globals.delayed_autoloads;
    if crate::zend_type_core::ptr_is_absent(delayed_autoloads.is_null()) {
        return;
    }
    let mut pos: HashPosition = 0 as HashPosition;
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut idx: zend_ulong = 0;
    while zend_hash_get_current_key_ex(delayed_autoloads, &raw mut name, &raw mut idx, &raw mut pos)
        as ::core::ffi::c_uint
        != HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_string_addref(name as *mut zend_string);
        zend_hash_del(delayed_autoloads, name as *mut zend_string);
        zend_lookup_class(name);
        zend_string_release(name as *mut zend_string);
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            zend_exception_uncaught_error(
                b"During inheritance of %s, while autoloading %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn resolve_delayed_variance_obligations(mut ce: *mut zend_class_entry) {
    let mut all_obligations: *mut HashTable = compiler_globals.delayed_variance_obligations;
    let mut num_key: zend_ulong = ce as uintptr_t as zend_ulong;
    let mut obligations: *const HashTable =
        zend_hash_index_find_ptr(all_obligations, num_key) as *const HashTable;
    let mut obligation: *mut variance_obligation = ::core::ptr::null_mut::<variance_obligation>();
    let mut __ht: *const HashTable = obligations;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while crate::zend_type_core::value_is_positive(_count) {
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            obligation = (*_z).value.ptr as *mut variance_obligation;
            check_variance_obligation(obligation);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_inheritance_check_override(ce);
    (*ce).ce_flags &= !ZEND_ACC_UNRESOLVED_VARIANCE as uint32_t;
    (*ce).ce_flags |= ZEND_ACC_LINKED as uint32_t;
    zend_hash_index_del(all_obligations, num_key);
}
unsafe extern "C" fn check_unrecoverable_load_failure(mut ce: *const zend_class_entry) {
    if crate::zend_type_core::ptr_is_present(compiler_globals.unlinked_uses.is_null())
        && zend_hash_index_del(
            compiler_globals.unlinked_uses,
            ce as uintptr_t as zend_long as zend_ulong,
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
    {
        zend_exception_uncaught_error(
            b"During inheritance of %s with variance dependencies\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_lazy_method_load(
    mut op_array: *const zend_op_array,
    mut ce: *mut zend_class_entry,
    mut pce: *const zend_class_entry,
) -> *mut zend_op_array {
    let mut new_op_array: *mut zend_op_array = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        ::core::mem::size_of::<zend_op_array>() as size_t,
    ) as *mut zend_op_array;
    memcpy(
        new_op_array as *mut ::core::ffi::c_void,
        op_array as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_op_array>() as size_t,
    );
    (*new_op_array).fn_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;
    (*new_op_array).scope = ce;
    (*new_op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    (*new_op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
    return new_op_array;
}
unsafe extern "C" fn zend_lazy_class_load(
    mut pce: *const zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    ) as *mut zend_class_entry;
    memcpy(
        ce as *mut ::core::ffi::c_void,
        pce as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    (*ce).ce_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;
    (*ce).refcount = 1 as ::core::ffi::c_int;
    (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
    if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_PRELOAD as uint32_t) {
        (*ce).mutable_data__ptr = zend_map_ptr_new() as *mut zend_class_mutable_data;
    } else {
        (*ce).mutable_data__ptr = ::core::ptr::null_mut::<zend_class_mutable_data>();
    }
    if crate::zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
        let mut dst: *mut zval = (if 0 != 0 {
            if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_properties_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_properties_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*ce).default_properties_count as size_t),
            )
        }) as *mut zval;
        let mut src: *mut zval = (*ce).default_properties_table as *mut zval;
        let mut end: *const zval = src.offset((*ce).default_properties_count as isize);
        (*ce).default_properties_table = dst as *mut zval;
        while src != end as *mut zval {
            *dst = *src;
            src = src.offset(1);
            dst = dst.offset(1);
        }
    }
    (*ce).function_table.pDestructor =
        Some(zend_function_dtor as unsafe extern "C" fn(*mut zval) -> ()) as dtor_func_t;
    if crate::zend_type_core::flags_are_clear((*ce).function_table.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        let mut p: *mut Bucket = (if 0 != 0 {
            if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ce).function_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ce).function_table.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ce).function_table.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ce).function_table.nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }) as *mut Bucket;
        memcpy(
            p as *mut ::core::ffi::c_void,
            ((*ce).function_table.c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *const ::core::ffi::c_void,
            ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ce).function_table.nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                ),
        );
        (*ce).function_table.c2rust_unnamed.arData = (p as *mut ::core::ffi::c_char).offset(
            ((*ce).function_table.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        p = (*ce).function_table.c2rust_unnamed.arData;
        let mut end_0: *const Bucket = p.offset((*ce).function_table.nNumUsed as isize);
        while p != end_0 as *mut Bucket {
            let mut op_array: *mut zend_op_array = (*p).val.value.ptr as *mut zend_op_array;
            (*p).val.value.ptr =
                zend_lazy_method_load(op_array, ce, pce) as *mut ::core::ffi::c_void;
            let mut new_op_array: *mut zend_op_array = (*p).val.value.ptr as *mut zend_op_array;
            if (*ce).constructor == op_array as *mut zend_function {
                (*ce).constructor = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).destructor == op_array as *mut zend_function {
                (*ce).destructor = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).clone == op_array as *mut zend_function {
                (*ce).clone = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__get == op_array as *mut zend_function {
                (*ce).__get = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__set == op_array as *mut zend_function {
                (*ce).__set = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__call == op_array as *mut zend_function {
                (*ce).__call = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__isset == op_array as *mut zend_function {
                (*ce).__isset = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__unset == op_array as *mut zend_function {
                (*ce).__unset = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__tostring == op_array as *mut zend_function {
                (*ce).__tostring = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__callstatic == op_array as *mut zend_function {
                (*ce).__callstatic = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__debugInfo == op_array as *mut zend_function {
                (*ce).__debugInfo = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__serialize == op_array as *mut zend_function {
                (*ce).__serialize = new_op_array as *mut zend_function as *mut zend_function;
            }
            if (*ce).__unserialize == op_array as *mut zend_function {
                (*ce).__unserialize = new_op_array as *mut zend_function as *mut zend_function;
            }
            p = p.offset(1);
        }
    }
    if crate::zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
        let mut dst_0: *mut zval = (if 0 != 0 {
            if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_static_members_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_static_members_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_static_members_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*ce).default_static_members_count as size_t),
            )
        }) as *mut zval;
        let mut src_0: *mut zval = (*ce).default_static_members_table as *mut zval;
        let mut end_1: *const zval = src_0.offset((*ce).default_static_members_count as isize);
        (*ce).default_static_members_table = dst_0 as *mut zval;
        while src_0 != end_1 as *mut zval {
            let mut _z1: *mut zval = dst_0;
            let mut _z2: *const zval = src_0;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            src_0 = src_0.offset(1);
            dst_0 = dst_0.offset(1);
        }
    }
    (*ce).static_members_table__ptr = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::flags_are_clear((*ce).properties_info.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        let mut p_0: *mut Bucket = (if 0 != 0 {
            if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ce).properties_info.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ce).properties_info.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ce).properties_info.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ce).properties_info.nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }) as *mut Bucket;
        memcpy(
            p_0 as *mut ::core::ffi::c_void,
            ((*ce).properties_info.c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *const ::core::ffi::c_void,
            ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ce).properties_info.nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                ),
        );
        (*ce).properties_info.c2rust_unnamed.arData = (p_0 as *mut ::core::ffi::c_char).offset(
            ((*ce).properties_info.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        p_0 = (*ce).properties_info.c2rust_unnamed.arData;
        let mut end_2: *const Bucket = p_0.offset((*ce).properties_info.nNumUsed as isize);
        while p_0 != end_2 as *mut Bucket {
            let mut new_prop_info: *mut zend_property_info =
                ::core::ptr::null_mut::<zend_property_info>();
            let mut prop_info: *const zend_property_info =
                (*p_0).val.value.ptr as *const zend_property_info;
            new_prop_info = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ::core::mem::size_of::<zend_property_info>() as size_t,
            ) as *mut zend_property_info;
            (*p_0).val.value.ptr = new_prop_info as *mut ::core::ffi::c_void;
            memcpy(
                new_prop_info as *mut ::core::ffi::c_void,
                prop_info as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_property_info>() as size_t,
            );
            (*new_prop_info).ce = ce;
            (*new_prop_info).prototype = new_prop_info;
            zend_type_copy_ctor(&raw mut (*new_prop_info).type_0, true_0 != 0, false_0 != 0);
            if crate::zend_type_core::ptr_is_present((*new_prop_info).hooks.is_null()) {
                (*new_prop_info).hooks = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    ZEND_PROPERTY_HOOK_STRUCT_SIZE,
                ) as *mut *mut zend_function;
                memcpy(
                    (*new_prop_info).hooks as *mut ::core::ffi::c_void,
                    (*prop_info).hooks as *const ::core::ffi::c_void,
                    ZEND_PROPERTY_HOOK_STRUCT_SIZE,
                );
                let mut i: uint32_t = 0 as uint32_t;
                while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                    if !(*(*new_prop_info).hooks.offset(i as isize)).is_null() {
                        let mut hook: *mut zend_op_array = zend_lazy_method_load(
                            *(*new_prop_info).hooks.offset(i as isize) as *mut zend_op_array,
                            ce,
                            pce,
                        );
                        (*hook).prop_info = new_prop_info;
                        (*new_prop_info).ce = ce;
                        let ref mut fresh19 = *(*new_prop_info).hooks.offset(i as isize);
                        *fresh19 = hook as *mut zend_function;
                    }
                    i = i.wrapping_add(1);
                }
            }
            p_0 = p_0.offset(1);
        }
    }
    if crate::zend_type_core::flags_are_clear((*ce).constants_table.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        let mut p_1: *mut Bucket = (if 0 != 0 {
            if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 8 as size_t
            {
                _emalloc_8()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 16 as size_t
            {
                _emalloc_16()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 24 as size_t
            {
                _emalloc_24()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 32 as size_t
            {
                _emalloc_32()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 40 as size_t
            {
                _emalloc_40()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 48 as size_t
            {
                _emalloc_48()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 56 as size_t
            {
                _emalloc_56()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 64 as size_t
            {
                _emalloc_64()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 80 as size_t
            {
                _emalloc_80()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 96 as size_t
            {
                _emalloc_96()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 112 as size_t
            {
                _emalloc_112()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 128 as size_t
            {
                _emalloc_128()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 160 as size_t
            {
                _emalloc_160()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 192 as size_t
            {
                _emalloc_192()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 224 as size_t
            {
                _emalloc_224()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 256 as size_t
            {
                _emalloc_256()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 320 as size_t
            {
                _emalloc_320()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 384 as size_t
            {
                _emalloc_384()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 448 as size_t
            {
                _emalloc_448()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 512 as size_t
            {
                _emalloc_512()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 640 as size_t
            {
                _emalloc_640()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 768 as size_t
            {
                _emalloc_768()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 896 as size_t
            {
                _emalloc_896()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if ((*ce).constants_table.nTableSize as size_t)
                .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((*ce).constants_table.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            } else {
                _emalloc_huge(
                    ((*ce).constants_table.nTableSize as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_add(
                            ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                        ),
                )
            }
        } else {
            _emalloc(
                ((*ce).constants_table.nTableSize as size_t)
                    .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_add(
                        ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                    ),
            )
        }) as *mut Bucket;
        memcpy(
            p_1 as *mut ::core::ffi::c_void,
            ((*ce).constants_table.c2rust_unnamed.arData as *mut ::core::ffi::c_char).offset(
                -(((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                    as isize),
            ) as *const ::core::ffi::c_void,
            ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                .wrapping_add(
                    ((*ce).constants_table.nNumUsed as size_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as size_t),
                ),
        );
        (*ce).constants_table.c2rust_unnamed.arData = (p_1 as *mut ::core::ffi::c_char).offset(
            ((*ce).constants_table.nTableMask.wrapping_neg() as size_t)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
        ) as *mut Bucket;
        p_1 = (*ce).constants_table.c2rust_unnamed.arData;
        let mut end_3: *const Bucket = p_1.offset((*ce).constants_table.nNumUsed as isize);
        while p_1 != end_3 as *mut Bucket {
            let mut new_c: *mut zend_class_constant =
                ::core::ptr::null_mut::<zend_class_constant>();
            let mut c: *const zend_class_constant =
                (*p_1).val.value.ptr as *const zend_class_constant;
            new_c = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                ::core::mem::size_of::<zend_class_constant>() as size_t,
            ) as *mut zend_class_constant;
            (*p_1).val.value.ptr = new_c as *mut ::core::ffi::c_void;
            memcpy(
                new_c as *mut ::core::ffi::c_void,
                c as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_class_constant>() as size_t,
            );
            (*new_c).ce = ce;
            p_1 = p_1.offset(1);
        }
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_do_link_class(
    mut ce: *mut zend_class_entry,
    mut lc_parent_name: *mut zend_string,
    mut key: *const zend_string,
) -> *mut zend_class_entry {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut parent: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut traits_and_interfaces: *mut *mut zend_class_entry =
        ::core::ptr::null_mut::<*mut zend_class_entry>();
    let mut proto: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut orig_linking_class: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut is_cacheable: uint32_t = (*ce).ce_flags & ZEND_ACC_IMMUTABLE as uint32_t;
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut use_heap: bool = false;
    use_heap = true_0 != 0;
    if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
        parent = zend_fetch_class_by_name(
            (*ce).c2rust_unnamed.parent_name,
            lc_parent_name,
            (ZEND_FETCH_CLASS_ALLOW_NEARLY_LINKED | ZEND_FETCH_CLASS_EXCEPTION) as uint32_t,
        );
        if crate::zend_type_core::ptr_is_absent(parent.is_null()) {
            check_unrecoverable_load_failure(ce);
            return ::core::ptr::null_mut::<zend_class_entry>();
        }
        if (*parent).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
            is_cacheable &= (*parent).ce_flags;
        }
    }
    if crate::zend_type_core::value_is_nonzero((*ce).num_traits) || crate::zend_type_core::value_is_nonzero((*ce).num_interfaces) {
        use_heap = ((::core::mem::size_of::<*mut zend_class_entry>() as usize)
            .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
            > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0;
        traits_and_interfaces = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
            if 0 != 0 {
                if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t).wrapping_mul(
                            (*ce).num_traits.wrapping_add((*ce).num_interfaces) as size_t,
                        ),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t).wrapping_mul(
                            (*ce).num_traits.wrapping_add((*ce).num_interfaces) as size_t,
                        ),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                        .wrapping_mul(
                            (*ce).num_traits.wrapping_add((*ce).num_interfaces) as size_t,
                        ),
                )
            }
        } else {
            alloca_allocations.push(::std::vec::from_elem(
                0,
                (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_traits.wrapping_add((*ce).num_interfaces) as usize)
                    as usize,
            ));
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut *mut zend_class_entry;
        i = 0 as uint32_t;
        while i < (*ce).num_traits {
            let mut trait_0: *mut zend_class_entry = zend_fetch_class_by_name(
                (*(*ce).trait_names.offset(i as isize)).name,
                (*(*ce).trait_names.offset(i as isize)).lc_name,
                (ZEND_FETCH_CLASS_TRAIT | ZEND_FETCH_CLASS_EXCEPTION) as uint32_t,
            );
            if crate::zend_type_core::ptr_is_absent(trait_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
                }
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            if ((*trait_0).ce_flags
                & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"%s cannot use %s - it is not a trait\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*trait_0).name).val as *mut ::core::ffi::c_char,
                );
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
                }
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            if ((*trait_0).ce_flags
                & ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_use_of_deprecated_trait(trait_0, (*ce).name);
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
                    }
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
            }
            j = 0 as uint32_t;
            while j < i {
                if *traits_and_interfaces.offset(j as isize) == trait_0 {
                    trait_0 = ::core::ptr::null_mut::<zend_class_entry>();
                    break;
                } else {
                    j = j.wrapping_add(1);
                }
            }
            let ref mut fresh8 = *traits_and_interfaces.offset(i as isize);
            *fresh8 = trait_0;
            if crate::zend_type_core::ptr_is_present(trait_0.is_null()) {
                if (*trait_0).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                    is_cacheable &= (*trait_0).ce_flags;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if crate::zend_type_core::value_is_nonzero((*ce).num_interfaces) {
        i = 0 as uint32_t;
        while i < (*ce).num_interfaces {
            let mut iface: *mut zend_class_entry = zend_fetch_class_by_name(
                (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).name,
                (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).lc_name,
                (ZEND_FETCH_CLASS_INTERFACE
                    | ZEND_FETCH_CLASS_ALLOW_NEARLY_LINKED
                    | ZEND_FETCH_CLASS_EXCEPTION) as uint32_t,
            );
            if crate::zend_type_core::ptr_is_absent(iface.is_null()) {
                check_unrecoverable_load_failure(ce);
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
                }
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            let ref mut fresh9 =
                *traits_and_interfaces.offset((*ce).num_traits.wrapping_add(i) as isize);
            *fresh9 = iface;
            if crate::zend_type_core::ptr_is_present(iface.is_null()) {
                if (*iface).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                    is_cacheable &= (*iface).ce_flags;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
        is_cacheable = false_0 as uint32_t;
    }
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) && crate::zend_type_core::value_is_nonzero(is_cacheable) {
        if zend_inheritance_cache_get.is_some() && zend_inheritance_cache_add.is_some() {
            let mut ret: *mut zend_class_entry = zend_inheritance_cache_get
                .expect("non-null function pointer")(
                ce, parent, traits_and_interfaces
            );
            if crate::zend_type_core::ptr_is_present(ret.is_null()) {
                if crate::zend_type_core::ptr_is_present(traits_and_interfaces.is_null()) {
                    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
                    }
                }
                zv = zend_hash_find_known_hash(
                    compiler_globals.class_table,
                    key as *const zend_string,
                ) as *mut zval;
                (*zv).value.ce = ret as *mut zend_class_entry;
                return ret;
            }
        } else {
            is_cacheable = 0 as uint32_t;
        }
        proto = ce;
    }
    let mut orig_record_errors: bool = executor_globals.record_errors;
    if !orig_record_errors {
        zend_begin_record_errors();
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
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
            ce = zend_lazy_class_load(ce);
            zv = zend_hash_find_known_hash(compiler_globals.class_table, key as *const zend_string)
                as *mut zval;
            (*zv).value.ce = ce as *mut zend_class_entry;
        } else if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_FILE_CACHED as uint32_t) {
            ce = zend_lazy_class_load(ce);
            (*ce).ce_flags &= !ZEND_ACC_FILE_CACHED as uint32_t;
            zv = zend_hash_find_known_hash(compiler_globals.class_table, key as *const zend_string)
                as *mut zval;
            (*zv).value.ce = ce as *mut zend_class_entry;
        }
        if crate::zend_type_core::ptr_is_present(compiler_globals.unlinked_uses.is_null()) {
            zend_hash_index_del(
                compiler_globals.unlinked_uses,
                ce as uintptr_t as zend_long as zend_ulong,
            );
        }
        orig_linking_class = compiler_globals.current_linking_class;
        compiler_globals.current_linking_class = if crate::zend_type_core::value_is_nonzero(is_cacheable) {
            ce
        } else {
            ::core::ptr::null_mut::<zend_class_entry>()
        };
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
            zend_enum_register_funcs(ce);
        }
        let mut trait_exclude_tables: *mut *mut HashTable =
            ::core::ptr::null_mut::<*mut HashTable>();
        let mut trait_aliases: *mut *mut zend_class_entry =
            ::core::ptr::null_mut::<*mut zend_class_entry>();
        let mut trait_contains_abstract_methods: bool = false_0 != 0;
        if crate::zend_type_core::value_is_nonzero((*ce).num_traits) {
            zend_traits_init_trait_structures(
                ce,
                traits_and_interfaces,
                &raw mut trait_exclude_tables,
                &raw mut trait_aliases,
            );
            zend_do_traits_method_binding(
                ce,
                traits_and_interfaces,
                trait_exclude_tables,
                trait_aliases,
                false_0 != 0,
                &raw mut trait_contains_abstract_methods,
            );
            zend_do_traits_constant_binding(ce, traits_and_interfaces);
            zend_do_traits_property_binding(ce, traits_and_interfaces);
            let mut fn_0: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
            let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    fn_0 = (*_z).value.ptr as *mut zend_function;
                    zend_fixup_trait_method(fn_0, ce);
                }
                _p = _p.offset(1);
            }
        }
        if crate::zend_type_core::ptr_is_present(parent.is_null()) {
            if crate::zend_type_core::flags_are_clear((*parent).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                add_dependency_obligation(ce, parent);
            }
            zend_do_inheritance(ce, parent);
        }
        if crate::zend_type_core::value_is_nonzero((*ce).num_traits) {
            if trait_contains_abstract_methods {
                zend_do_traits_method_binding(
                    ce,
                    traits_and_interfaces,
                    trait_exclude_tables,
                    trait_aliases,
                    true_0 != 0,
                    &raw mut trait_contains_abstract_methods,
                );
                let mut fn_1: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
                let mut __ht_0: *const HashTable = &raw mut (*ce).function_table;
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
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        fn_1 = (*_z_0).value.ptr as *mut zend_function;
                        zend_fixup_trait_method(fn_1, ce);
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
            if crate::zend_type_core::ptr_is_present(trait_exclude_tables.is_null()) {
                i = 0 as uint32_t;
                while i < (*ce).num_traits {
                    if !(*traits_and_interfaces.offset(i as isize)).is_null() {
                        if !(*trait_exclude_tables.offset(i as isize)).is_null() {
                            zend_hash_destroy(*trait_exclude_tables.offset(i as isize));
                            if 0 != 0 {
                                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                                    _efree_8(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 16 as usize
                                {
                                    _efree_16(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 24 as usize
                                {
                                    _efree_24(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 32 as usize
                                {
                                    _efree_32(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 40 as usize
                                {
                                    _efree_40(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 48 as usize
                                {
                                    _efree_48(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 56 as usize
                                {
                                    _efree_56(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 64 as usize
                                {
                                    _efree_64(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 80 as usize
                                {
                                    _efree_80(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 96 as usize
                                {
                                    _efree_96(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 112 as usize
                                {
                                    _efree_112(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 128 as usize
                                {
                                    _efree_128(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 160 as usize
                                {
                                    _efree_160(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 192 as usize
                                {
                                    _efree_192(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 224 as usize
                                {
                                    _efree_224(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 256 as usize
                                {
                                    _efree_256(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 320 as usize
                                {
                                    _efree_320(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 384 as usize
                                {
                                    _efree_384(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 448 as usize
                                {
                                    _efree_448(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 512 as usize
                                {
                                    _efree_512(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 640 as usize
                                {
                                    _efree_640(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 768 as usize
                                {
                                    _efree_768(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 896 as usize
                                {
                                    _efree_896(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1024 as usize
                                {
                                    _efree_1024(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1280 as usize
                                {
                                    _efree_1280(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1536 as usize
                                {
                                    _efree_1536(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1792 as usize
                                {
                                    _efree_1792(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2048 as usize
                                {
                                    _efree_2048(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2560 as usize
                                {
                                    _efree_2560(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 3072 as usize
                                {
                                    _efree_3072(*trait_exclude_tables.offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _efree_large(
                                        *trait_exclude_tables.offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<HashTable>() as size_t,
                                    );
                                } else {
                                    _efree_huge(
                                        *trait_exclude_tables.offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<HashTable>() as size_t,
                                    );
                                }
                            } else {
                                _efree(*trait_exclude_tables.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
                _efree(trait_exclude_tables as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present(trait_aliases.is_null()) {
                _efree(trait_aliases as *mut ::core::ffi::c_void);
            }
        }
        if crate::zend_type_core::value_is_nonzero((*ce).num_interfaces) {
            let mut num_parent_interfaces: uint32_t = if crate::zend_type_core::ptr_is_present(parent.is_null()) {
                (*parent).num_interfaces
            } else {
                0 as uint32_t
            };
            let mut interfaces: *mut *mut zend_class_entry = (if 0 != 0 {
                if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<*mut zend_class_entry>() as usize)
                    .wrapping_mul((*ce).num_interfaces.wrapping_add(num_parent_interfaces) as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t).wrapping_mul(
                            (*ce).num_interfaces.wrapping_add(num_parent_interfaces) as size_t,
                        ),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t).wrapping_mul(
                            (*ce).num_interfaces.wrapping_add(num_parent_interfaces) as size_t,
                        ),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<*mut zend_class_entry>() as size_t).wrapping_mul(
                        (*ce).num_interfaces.wrapping_add(num_parent_interfaces) as size_t,
                    ),
                )
            })
                as *mut *mut zend_class_entry;
            if crate::zend_type_core::value_is_nonzero(num_parent_interfaces) {
                memcpy(
                    interfaces as *mut ::core::ffi::c_void,
                    (*parent).c2rust_unnamed_1.interfaces as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                        .wrapping_mul(num_parent_interfaces as size_t),
                );
            }
            memcpy(
                interfaces.offset(num_parent_interfaces as isize) as *mut ::core::ffi::c_void,
                traits_and_interfaces.offset((*ce).num_traits as isize)
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                    .wrapping_mul((*ce).num_interfaces as size_t),
            );
            zend_do_implement_interfaces(ce, interfaces);
        } else if crate::zend_type_core::ptr_is_present(parent.is_null()) && crate::zend_type_core::value_is_nonzero((*parent).num_interfaces) {
            zend_do_inherit_interfaces(ce, parent);
        }
        if (*ce).ce_flags & (ZEND_ACC_INTERFACE | ZEND_ACC_TRAIT) as uint32_t == 0
            && (*ce).ce_flags
                & (ZEND_ACC_IMPLICIT_ABSTRACT_CLASS | ZEND_ACC_EXPLICIT_ABSTRACT_CLASS) as uint32_t
                != 0
        {
            zend_verify_abstract_class(ce);
        }
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
            zend_verify_enum(ce);
        }
        if crate::zend_type_core::value_is_nonzero((*ce).num_hooked_prop_variance_checks) {
            let mut prop_info: *const zend_property_info =
                ::core::ptr::null::<zend_property_info>();
            let mut __ht_1: *const HashTable = &raw mut (*ce).properties_info;
            let mut _p_1: *mut Bucket = (*__ht_1)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_1: *const Bucket = (*__ht_1)
                .c2rust_unnamed
                .arData
                .offset((*__ht_1).nNumUsed as isize);
            while _p_1 != _end_1 as *mut Bucket {
                let mut _z_1: *mut zval = &raw mut (*_p_1).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    prop_info = (*_z_1).value.ptr as *const zend_property_info;
                    if (*prop_info).ce == ce
                        && crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null())
                        && !(*(*prop_info)
                            .hooks
                            .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize))
                        .is_null()
                    {
                        match zend_verify_property_hook_variance(
                            prop_info,
                            *(*prop_info)
                                .hooks
                                .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize),
                        ) as ::core::ffi::c_int
                        {
                            0 => {
                                zend_hooked_property_variance_error(prop_info);
                            }
                            -1 => {
                                add_property_hook_obligation(
                                    ce,
                                    prop_info,
                                    *(*prop_info).hooks.offset(
                                        ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize,
                                    ),
                                );
                            }
                            1 => {
                                unreachable!();
                            }
                            2 | _ => {}
                        }
                    }
                }
                _p_1 = _p_1.offset(1);
            }
        }
        if crate::zend_type_core::ptr_is_present((*ce).__tostring.is_null())
            && crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t)
            && !zend_class_implements_interface(ce, zend_ce_stringable)
        {
            (*ce).ce_flags |= ZEND_ACC_RESOLVED_INTERFACES as uint32_t;
            (*ce).num_interfaces = (*ce).num_interfaces.wrapping_add(1);
            (*ce).c2rust_unnamed_1.interfaces =
                (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                    __zend_realloc(
                        (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                            .wrapping_mul((*ce).num_interfaces as size_t),
                    )
                } else {
                    _erealloc(
                        (*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void,
                        (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
                            .wrapping_mul((*ce).num_interfaces as size_t),
                    )
                }) as *mut *mut zend_class_entry;
            let ref mut fresh10 = *(*ce)
                .c2rust_unnamed_1
                .interfaces
                .offset((*ce).num_interfaces.wrapping_sub(1 as uint32_t) as isize);
            *fresh10 = zend_ce_stringable as *mut zend_class_entry;
            do_interface_implementation(ce, zend_ce_stringable);
        }
        zend_build_properties_info_table(ce);
    } else {
        executor_globals.bailout = __orig_bailout;
        if !orig_record_errors {
            executor_globals.record_errors = false_0 != 0;
            zend_free_recorded_errors();
        }
        _zend_bailout(
            b"/home/hatch/workspace/php-src/Zend/zend_inheritance.c\0" as *const u8
                as *const ::core::ffi::c_char,
            3765 as uint32_t,
        );
    }
    executor_globals.bailout = __orig_bailout;
    executor_globals.record_errors = orig_record_errors;
    if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_UNRESOLVED_VARIANCE as uint32_t) {
        zend_inheritance_check_override(ce);
        (*ce).ce_flags |= ZEND_ACC_LINKED as uint32_t;
    } else {
        (*ce).ce_flags |= ZEND_ACC_NEARLY_LINKED as uint32_t;
        if crate::zend_type_core::ptr_is_present(compiler_globals.current_linking_class.is_null()) {
            (*ce).ce_flags |= ZEND_ACC_CACHEABLE as uint32_t;
        }
        load_delayed_classes(ce);
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_UNRESOLVED_VARIANCE as uint32_t) {
            resolve_delayed_variance_obligations(ce);
        }
        if crate::zend_type_core::ptr_is_present(compiler_globals.unlinked_uses.is_null())
            && zend_hash_index_exists(
                compiler_globals.unlinked_uses,
                ce as uintptr_t as zend_long as zend_ulong,
            ) as ::core::ffi::c_int
                != 0
        {
            (*ce).ce_flags &= !ZEND_ACC_CACHEABLE as uint32_t;
        }
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_CACHEABLE as uint32_t) {
            (*ce).ce_flags &= !ZEND_ACC_CACHEABLE as uint32_t;
        } else {
            compiler_globals.current_linking_class = ::core::ptr::null_mut::<zend_class_entry>();
        }
    }
    let mut was_cacheable: bool = crate::zend_type_core::value_is_nonzero(is_cacheable);
    if crate::zend_type_core::ptr_is_absent(compiler_globals.current_linking_class.is_null()) {
        is_cacheable = 0 as uint32_t;
    }
    compiler_globals.current_linking_class = orig_linking_class;
    if crate::zend_type_core::value_is_nonzero(is_cacheable) {
        let mut ht: *mut HashTable = (*ce).inheritance_cache as *mut HashTable;
        let mut new_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
        new_ce = zend_inheritance_cache_add.expect("non-null function pointer")(
            ce,
            proto,
            parent,
            traits_and_interfaces,
            ht,
        );
        if crate::zend_type_core::ptr_is_present(new_ce.is_null()) {
            zv = zend_hash_find_known_hash(compiler_globals.class_table, key as *const zend_string)
                as *mut zval;
            ce = new_ce;
            (*zv).value.ce = ce as *mut zend_class_entry;
        }
        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
            zend_hash_destroy(ht);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072(ht as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        ht as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        ht as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree(ht as *mut ::core::ffi::c_void);
            }
        }
    } else if crate::zend_type_core::value_is_nonzero(was_cacheable as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*ce).inheritance_cache.is_null()) {
        let mut ht_0: *mut HashTable = (*ce).inheritance_cache as *mut HashTable;
        (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
        zend_hash_destroy(ht_0);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(ht_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    ht_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    ht_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(ht_0 as *mut ::core::ffi::c_void);
        }
    }
    if !orig_record_errors {
        zend_emit_recorded_errors();
        zend_free_recorded_errors();
    }
    if crate::zend_type_core::ptr_is_present(traits_and_interfaces.is_null()) {
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(traits_and_interfaces as *mut ::core::ffi::c_void);
        }
    }
    if zstr_has_ce_cache((*ce).name) {
        if 1 as ::core::ffi::c_int == 0
            || ((zend_gc_refcount(&raw mut (*(*ce).name).gc).wrapping_sub(1 as uint32_t) as usize)
                .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            let ref mut fresh11 = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset(zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize)
                as *mut *mut ::core::ffi::c_void
                as *mut *mut zend_class_entry);
            *fresh11 = ce;
        }
    }
    return ce;
}
unsafe extern "C" fn zend_can_early_bind(
    mut ce: *mut zend_class_entry,
    mut parent_ce: *const zend_class_entry,
) -> inheritance_status {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut parent_func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut parent_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    let mut parent_const: *const zend_class_constant = ::core::ptr::null::<zend_class_constant>();
    let mut overall_status: inheritance_status = INHERITANCE_SUCCESS;
    let mut __ht: *const HashTable = &raw const (*parent_ce).function_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p).key as *mut zend_string;
            parent_func = (*_z).value.ptr as *mut zend_function;
            let mut zv: *mut zval =
                zend_hash_find_known_hash(&raw mut (*ce).function_table, key) as *mut zval;
            if crate::zend_type_core::ptr_is_present(zv.is_null()) {
                let mut child_func: *mut zend_function = (*zv).value.func as *mut zend_function;
                let mut status: inheritance_status = do_inheritance_check_on_method(
                    child_func,
                    (*child_func).common.scope,
                    parent_func,
                    (*parent_func).common.scope,
                    ce,
                    ::core::ptr::null_mut::<zval>(),
                    (ZEND_INHERITANCE_CHECK_SILENT
                        | ZEND_INHERITANCE_CHECK_PROTO
                        | ZEND_INHERITANCE_CHECK_VISIBILITY) as uint32_t,
                );
                if (status as ::core::ffi::c_int == INHERITANCE_WARNING as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    overall_status = INHERITANCE_WARNING;
                } else if (status as ::core::ffi::c_int
                    != INHERITANCE_SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return status;
                }
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw const (*parent_ce).properties_info;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p_0).key as *mut zend_string;
            parent_info = (*_z_0).value.ptr as *const zend_property_info;
            let mut zv_0: *const zval = ::core::ptr::null::<zval>();
            if !(crate::zend_type_core::flags_any_set((*parent_info).flags, ZEND_ACC_PRIVATE as uint32_t)
                || !((*parent_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                    != 0 as uint32_t))
            {
                zv_0 = zend_hash_find_known_hash(&raw mut (*ce).properties_info, key);
                if crate::zend_type_core::ptr_is_present(zv_0.is_null()) {
                    let mut child_info: *const zend_property_info =
                        (*zv_0).value.ptr as *const zend_property_info;
                    if (*child_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
                    {
                        let mut status_0: inheritance_status = verify_property_type_compatibility(
                            parent_info,
                            child_info,
                            prop_get_variance(parent_info),
                            false_0 != 0,
                            false_0 != 0,
                        );
                        if (status_0 as ::core::ffi::c_int
                            != INHERITANCE_SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            return status_0;
                        }
                    }
                }
            }
        }
        _p_0 = _p_0.offset(1);
    }
    let mut __ht_1: *const HashTable = &raw const (*parent_ce).constants_table;
    let mut _p_1: *mut Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_1: *const Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset((*__ht_1).nNumUsed as isize);
    while _p_1 != _end_1 as *mut Bucket {
        let mut _z_1: *mut zval = &raw mut (*_p_1).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_1 = (*_z_1).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p_1).key as *mut zend_string;
            parent_const = (*_z_1).value.ptr as *const zend_class_constant;
            let mut zv_1: *const zval = ::core::ptr::null::<zval>();
            if !(crate::zend_type_core::flags_any_set((*parent_const).value.u2.constant_flags, ZEND_ACC_PRIVATE as uint32_t)
                || !((*parent_const).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                    != 0 as uint32_t))
            {
                zv_1 = zend_hash_find_known_hash(&raw mut (*ce).constants_table, key);
                if crate::zend_type_core::ptr_is_present(zv_1.is_null()) {
                    let mut child_const: *const zend_class_constant =
                        (*zv_1).value.ptr as *const zend_class_constant;
                    if (*child_const).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                        != 0 as uint32_t
                    {
                        let mut status_1: inheritance_status =
                            class_constant_types_compatible(parent_const, child_const);
                        if (status_1 as ::core::ffi::c_int
                            != INHERITANCE_SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            return status_1;
                        }
                    }
                }
            }
        }
        _p_1 = _p_1.offset(1);
    }
    return overall_status;
}
#[inline(always)]
unsafe extern "C" fn register_early_bound_ce(
    mut delayed_early_binding: *mut zval,
    mut lcname: *mut zend_string,
    mut ce: *mut zend_class_entry,
) -> bool {
    if crate::zend_type_core::ptr_is_present(delayed_early_binding.is_null()) {
        if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if !zend_hash_set_bucket_key(
                executor_globals.class_table,
                delayed_early_binding as *mut Bucket,
                lcname as *mut zend_string,
            )
            .is_null()
            {
                (*delayed_early_binding).value.ce = ce as *mut zend_class_entry;
                return true_0 != 0;
            }
        } else if !zend_hash_add_ptr(
            executor_globals.class_table,
            lcname as *mut zend_string,
            ce as *mut ::core::ffi::c_void,
        )
        .is_null()
        {
            return true_0 != 0;
        }
        let mut old_ce: *mut zend_class_entry =
            zend_hash_find_ptr(executor_globals.class_table, lcname as *mut zend_string)
                as *mut zend_class_entry;
        zend_class_redeclaration_error(E_COMPILE_ERROR, old_ce);
        return false_0 != 0;
    }
    if !zend_hash_add_ptr(
        compiler_globals.class_table,
        lcname as *mut zend_string,
        ce as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_early_bind(
    mut ce: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
    mut lcname: *mut zend_string,
    mut delayed_early_binding: *mut zval,
) -> *mut zend_class_entry {
    let mut status: inheritance_status = INHERITANCE_ERROR;
    let mut proto: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut orig_linking_class: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
        if !register_early_bound_ce(delayed_early_binding, lcname, ce) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return ::core::ptr::null_mut::<zend_class_entry>();
        }
        zend_observer_class_linked_notify(ce, lcname);
        return ce;
    }
    let mut is_cacheable: uint32_t = (*ce).ce_flags & ZEND_ACC_IMMUTABLE as uint32_t;
    if (*parent_ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        is_cacheable &= (*parent_ce).ce_flags;
    }
    if crate::zend_type_core::value_is_nonzero(is_cacheable) {
        if zend_inheritance_cache_get.is_some() && zend_inheritance_cache_add.is_some() {
            let mut ret: *mut zend_class_entry = zend_inheritance_cache_get
                .expect("non-null function pointer")(
                ce,
                parent_ce,
                ::core::ptr::null_mut::<*mut zend_class_entry>(),
            );
            if crate::zend_type_core::ptr_is_present(ret.is_null()) {
                if !register_early_bound_ce(delayed_early_binding, lcname, ret)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
                zend_observer_class_linked_notify(ret, lcname);
                return ret;
            }
        } else {
            is_cacheable = 0 as uint32_t;
        }
        proto = ce;
    }
    orig_linking_class = compiler_globals.current_linking_class;
    compiler_globals.current_linking_class = ::core::ptr::null_mut::<zend_class_entry>();
    status = zend_can_early_bind(ce, parent_ce);
    compiler_globals.current_linking_class = orig_linking_class;
    if (status as ::core::ffi::c_int != INHERITANCE_UNRESOLVED as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
            ce = zend_lazy_class_load(ce);
        } else if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_FILE_CACHED as uint32_t) {
            ce = zend_lazy_class_load(ce);
            (*ce).ce_flags &= !ZEND_ACC_FILE_CACHED as uint32_t;
        }
        if !register_early_bound_ce(delayed_early_binding, lcname, ce) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return ::core::ptr::null_mut::<zend_class_entry>();
        }
        orig_linking_class = compiler_globals.current_linking_class;
        compiler_globals.current_linking_class = if crate::zend_type_core::value_is_nonzero(is_cacheable) {
            ce
        } else {
            ::core::ptr::null_mut::<zend_class_entry>()
        };
        let mut orig_record_errors: bool = executor_globals.record_errors;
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
            compiler_globals.zend_lineno = (*ce).info.user.line_start as ::core::ffi::c_int;
            if !orig_record_errors {
                zend_begin_record_errors();
            }
            zend_do_inheritance_ex(
                ce,
                parent_ce,
                status as ::core::ffi::c_int == INHERITANCE_SUCCESS as ::core::ffi::c_int,
            );
            if crate::zend_type_core::ptr_is_present(parent_ce.is_null()) && crate::zend_type_core::value_is_nonzero((*parent_ce).num_interfaces) {
                zend_do_inherit_interfaces(ce, parent_ce);
            }
            zend_build_properties_info_table(ce);
            if (*ce).ce_flags
                & (ZEND_ACC_IMPLICIT_ABSTRACT_CLASS
                    | ZEND_ACC_INTERFACE
                    | ZEND_ACC_TRAIT
                    | ZEND_ACC_EXPLICIT_ABSTRACT_CLASS) as uint32_t
                == ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t
            {
                zend_verify_abstract_class(ce);
            }
            zend_inheritance_check_override(ce);
            (*ce).ce_flags |= ZEND_ACC_LINKED as uint32_t;
            compiler_globals.current_linking_class = orig_linking_class;
        } else {
            executor_globals.bailout = __orig_bailout;
            if !orig_record_errors {
                executor_globals.record_errors = false_0 != 0;
                zend_free_recorded_errors();
            }
            _zend_bailout(
                b"/home/hatch/workspace/php-src/Zend/zend_inheritance.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                4017 as uint32_t,
            );
        }
        executor_globals.bailout = __orig_bailout;
        if crate::zend_type_core::value_is_nonzero(is_cacheable) {
            let mut ht: *mut HashTable = (*ce).inheritance_cache as *mut HashTable;
            let mut new_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
            (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
            new_ce = zend_inheritance_cache_add.expect("non-null function pointer")(
                ce,
                proto,
                parent_ce,
                ::core::ptr::null_mut::<*mut zend_class_entry>(),
                ht,
            );
            if crate::zend_type_core::ptr_is_present(new_ce.is_null()) {
                let mut zv: *mut zval =
                    zend_hash_find_known_hash(compiler_globals.class_table, lcname) as *mut zval;
                ce = new_ce;
                (*zv).value.ce = ce as *mut zend_class_entry;
            }
            if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                zend_hash_destroy(ht);
                if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _efree_8(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                        _efree_16(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                        _efree_24(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                        _efree_32(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                        _efree_40(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                        _efree_48(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                        _efree_56(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                        _efree_64(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                        _efree_80(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                        _efree_96(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                        _efree_112(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                        _efree_128(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                        _efree_160(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                        _efree_192(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                        _efree_224(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                        _efree_256(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                        _efree_320(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                        _efree_384(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                        _efree_448(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                        _efree_512(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                        _efree_640(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                        _efree_768(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                        _efree_896(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                        _efree_1024(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                        _efree_1280(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                        _efree_1536(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                        _efree_1792(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                        _efree_2048(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                        _efree_2560(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                        _efree_3072(ht as *mut ::core::ffi::c_void);
                    } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _efree_large(
                            ht as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<HashTable>() as size_t,
                        );
                    } else {
                        _efree_huge(
                            ht as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<HashTable>() as size_t,
                        );
                    }
                } else {
                    _efree(ht as *mut ::core::ffi::c_void);
                }
            }
        }
        if !orig_record_errors {
            zend_emit_recorded_errors();
            zend_free_recorded_errors();
        }
        if zstr_has_ce_cache((*ce).name) {
            if 1 as ::core::ffi::c_int == 0
                || ((zend_gc_refcount(&raw mut (*(*ce).name).gc).wrapping_sub(1 as uint32_t)
                    as usize)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                let ref mut fresh20 = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_class_entry);
                *fresh20 = ce;
            }
        }
        zend_observer_class_linked_notify(ce, lcname);
        return ce;
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
#[inline(always)]
unsafe extern "C" fn zend_do_inheritance(
    mut ce: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
) {
    zend_do_inheritance_ex(ce, parent_ce, 0 as ::core::ffi::c_int != 0);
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
        current_block_11 = 15125791020887928455;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 15125791020887928455;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        15125791020887928455 => {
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
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_COMPILE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
#[inline]
unsafe extern "C" fn zend_observer_class_linked_notify(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
) {
    if zend_observer_class_linked_observed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _zend_observer_class_linked_notify(ce, name);
    }
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAY_BE_NULL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NULL;
pub const MAY_BE_FALSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_FALSE;
pub const MAY_BE_TRUE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_TRUE;
pub const MAY_BE_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_LONG;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_DOUBLE;
pub const MAY_BE_STRING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STRING;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_ARRAY;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_OBJECT;
pub const MAY_BE_RESOURCE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_RESOURCE;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | MAY_BE_RESOURCE;
pub const MAY_BE_CALLABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_CALLABLE;
pub const MAY_BE_NEVER: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NEVER;
pub const MAY_BE_STATIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STATIC;
pub const CONST_OWNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

// Hand-written (round 5): `zend_is_class_subtype_of_type` failed to
// translate in c2rust ("name not declared: 'zend_ce_closure'").
// Faithful manual translation of Zend/zend_inheritance.c:474-595.
// `zend_ce_closure` is extern here; gen-shim stubs it NULL until
// zend_closures.c lands (then it resolves to the real class entry).
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}

unsafe extern "C" fn zend_is_class_subtype_of_type(
    mut fe_scope: *mut zend_class_entry,
    mut fe_class_name: *mut zend_string,
    mut proto_scope: *mut zend_class_entry,
    proto_type: zend_type,
) -> inheritance_status {
    let mut fe_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut have_unresolved: bool = false;

    /* If the parent has 'object' as a return type, any class satisfies the co-variant check */
    if crate::zend_type_core::flags_any_set(proto_type.type_mask, MAY_BE_OBJECT as uint32_t) {
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            have_unresolved = true;
        } else {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    /* If the parent has 'callable' as a return type, then Closure satisfies the co-variant check */
    if crate::zend_type_core::flags_any_set(proto_type.type_mask, MAY_BE_CALLABLE as uint32_t) {
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            have_unresolved = true;
        } else if fe_ce == zend_ce_closure {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    /* If the parent has 'static' as a return type, then final classes could replace it with self */
    if crate::zend_type_core::flags_any_set(proto_type.type_mask, MAY_BE_STATIC as uint32_t)
        && crate::zend_type_core::flags_any_set((*fe_scope).ce_flags, ZEND_ACC_FINAL as uint32_t)
    {
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
            have_unresolved = true;
        } else if fe_ce == fe_scope {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    let is_intersection: bool =
        proto_type.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t;
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if proto_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = proto_type.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const proto_type;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    while _cur < _end {
        let single_type: *const zend_type = _cur;
        _cur = _cur.offset(1);
        if (*single_type).type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
            let subtype_status: inheritance_status = zend_is_class_subtype_of_type(
                fe_scope,
                fe_class_name,
                proto_scope,
                *single_type,
            );
            match subtype_status {
                INHERITANCE_ERROR => {
                    if is_intersection {
                        return INHERITANCE_ERROR;
                    }
                    continue;
                }
                INHERITANCE_UNRESOLVED => {
                    have_unresolved = true;
                    continue;
                }
                INHERITANCE_SUCCESS => {
                    if !is_intersection {
                        return INHERITANCE_SUCCESS;
                    }
                    continue;
                }
                _ => continue,
            }
        }

        let mut proto_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut proto_class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            proto_class_name =
                resolve_class_name(proto_scope, (*single_type).ptr as *mut zend_string);
            // zend_string_equals_ci(fe_class_name, proto_class_name),
            // inlined (the macro: equal lengths + zend_binary_strcasecmp == 0).
            if (*fe_class_name).len == (*proto_class_name).len
                && zend_binary_strcasecmp(
                    &raw const (*fe_class_name).val as *const ::core::ffi::c_char,
                    (*fe_class_name).len,
                    &raw const (*proto_class_name).val as *const ::core::ffi::c_char,
                    (*proto_class_name).len,
                ) == 0
            {
                if !is_intersection {
                    return INHERITANCE_SUCCESS;
                }
                continue;
            }

            if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) {
                fe_ce = lookup_class(fe_scope, fe_class_name);
            }
            proto_ce = lookup_class(proto_scope, proto_class_name);
        } else {
            /* standard type */
            continue;
        }

        if crate::zend_type_core::ptr_is_absent(fe_ce.is_null()) || crate::zend_type_core::ptr_is_absent(proto_ce.is_null()) {
            have_unresolved = true;
            continue;
        }
        if unlinked_instanceof(fe_ce, proto_ce) {
            track_class_dependency(fe_ce, fe_class_name);
            track_class_dependency(proto_ce, proto_class_name);
            if !is_intersection {
                return INHERITANCE_SUCCESS;
            }
        } else if is_intersection {
            return INHERITANCE_ERROR;
        }
    }

    if have_unresolved {
        return INHERITANCE_UNRESOLVED;
    }
    return if is_intersection {
        INHERITANCE_SUCCESS
    } else {
        INHERITANCE_ERROR
    };
}
