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

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    static mut zend_printf: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>;
    static mut zend_write: zend_write_func_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut zend_uv: zend_utility_values;
    fn zend_get_configuration_directive(name: *mut zend_string) -> *mut zval;
    static mut module_registry: HashTable;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_new_interned_string: zend_new_interned_string_func_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn smart_str_append_escaped(str: *mut smart_str, s: *const ::core::ffi::c_char, l: size_t);
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
pub type bucket_compare_func_t =
    Option<unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_utility_values {
    pub html_errors: bool,
}
pub type zend_utility_values = _zend_utility_values;
pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
pub type zend_ini_parse_quantity_signed_result_t = ::core::ffi::c_uint;
pub const ZEND_INI_PARSE_QUANTITY_UNSIGNED: zend_ini_parse_quantity_signed_result_t = 1;
pub const ZEND_INI_PARSE_QUANTITY_SIGNED: zend_ini_parse_quantity_signed_result_t = 0;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const ZEND_ULONG_MAX: ::core::ffi::c_ulong = UINT64_MAX;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const MODULE_TEMPORARY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INI_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ORIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_HTACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_IN_REQUEST: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE
    | ZEND_INI_STAGE_DEACTIVATE
    | ZEND_INI_STAGE_RUNTIME
    | ZEND_INI_STAGE_HTACCESS;
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL_0;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL_0;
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
    if !zv.is_null() {
        return (*zv).value.ptr;
    } else {
        return NULL_0;
    };
}
static mut registered_zend_ini_directives: *mut HashTable =
    ::core::ptr::null::<HashTable>() as *mut HashTable;
#[inline]
unsafe extern "C" fn zend_is_whitespace(mut c: ::core::ffi::c_char) -> bool {
    return c as ::core::ffi::c_int == ' ' as i32
        || c as ::core::ffi::c_int == '\t' as i32
        || c as ::core::ffi::c_int == '\n' as i32
        || c as ::core::ffi::c_int == '\r' as i32
        || c as ::core::ffi::c_int == '\u{b}' as i32
        || c as ::core::ffi::c_int == '\u{c}' as i32;
}
unsafe extern "C" fn zend_remove_ini_entries(
    mut el: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ini_entry: *mut zend_ini_entry = (*el).value.ptr as *mut zend_ini_entry;
    let mut module_number: ::core::ffi::c_int = *(arg as *mut ::core::ffi::c_int);
    return ((*ini_entry).module_number == module_number) as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_restore_ini_entry_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut stage: ::core::ffi::c_int,
) -> zend_result {
    let mut result: zend_result = FAILURE;
    if (*ini_entry).modified != 0 {
        if (*ini_entry).on_modify.is_some() {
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
                result = (*ini_entry).on_modify.expect("non-null function pointer")(
                    ini_entry,
                    (*ini_entry).orig_value,
                    (*ini_entry).mh_arg1,
                    (*ini_entry).mh_arg2,
                    (*ini_entry).mh_arg3,
                    stage,
                ) as zend_result;
            }
            executor_globals.bailout = __orig_bailout;
        }
        if stage == ZEND_INI_STAGE_RUNTIME
            && result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
        if (*ini_entry).value != (*ini_entry).orig_value {
            zend_string_release((*ini_entry).value as *mut zend_string);
        }
        (*ini_entry).value = (*ini_entry).orig_value;
        (*ini_entry).modifiable = (*ini_entry).orig_modifiable;
        (*ini_entry).modified = 0 as uint8_t;
        (*ini_entry).orig_value = ::core::ptr::null_mut::<zend_string>();
        (*ini_entry).orig_modifiable = 0 as uint8_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn free_ini_entry(mut zv: *mut zval) {
    let mut entry: *mut zend_ini_entry = (*zv).value.ptr as *mut zend_ini_entry;
    zend_string_release_ex(
        (*entry).name as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
    );
    if !(*entry).value.is_null() {
        zend_string_release((*entry).value as *mut zend_string);
    }
    if !(*entry).orig_value.is_null() {
        zend_string_release_ex(
            (*entry).orig_value as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
    }
    free(entry as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_startup() {
    registered_zend_ini_directives =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    executor_globals.ini_directives = registered_zend_ini_directives;
    executor_globals.modified_ini_directives = ::core::ptr::null_mut::<HashTable>();
    executor_globals.error_reporting_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    _zend_hash_init(
        registered_zend_ini_directives,
        128 as uint32_t,
        Some(free_ini_entry as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_shutdown() {
    zend_ini_dtor(executor_globals.ini_directives);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_dtor(mut ini_directives: *mut HashTable) {
    zend_hash_destroy(ini_directives);
    free(ini_directives as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_global_shutdown() {
    zend_hash_destroy(registered_zend_ini_directives);
    free(registered_zend_ini_directives as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_deactivate() {
    if !executor_globals.modified_ini_directives.is_null() {
        let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
        let mut __ht: *const HashTable = executor_globals.modified_ini_directives;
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                ini_entry = (*_z).value.ptr as *mut zend_ini_entry;
                zend_restore_ini_entry_cb(ini_entry, ZEND_INI_STAGE_DEACTIVATE);
            }
            _p = _p.offset(1);
        }
        zend_hash_destroy(executor_globals.modified_ini_directives);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    executor_globals.modified_ini_directives as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    executor_globals.modified_ini_directives as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(executor_globals.modified_ini_directives as *mut ::core::ffi::c_void);
        }
        executor_globals.modified_ini_directives = ::core::ptr::null_mut::<HashTable>();
    }
}
unsafe extern "C" fn ini_key_compare(mut f: *mut Bucket, mut s: *mut Bucket) -> ::core::ffi::c_int {
    if (*f).key.is_null() && (*s).key.is_null() {
        if (*f).h > (*s).h {
            return -(1 as ::core::ffi::c_int);
        } else if (*f).h < (*s).h {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    } else if (*f).key.is_null() {
        return -(1 as ::core::ffi::c_int);
    } else if (*s).key.is_null() {
        return 1 as ::core::ffi::c_int;
    } else {
        return zend_binary_strcasecmp(
            &raw mut (*(*f).key).val as *mut ::core::ffi::c_char,
            (*(*f).key).len,
            &raw mut (*(*s).key).val as *mut ::core::ffi::c_char,
            (*(*s).key).len,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_sort_entries() {
    zend_hash_sort(
        executor_globals.ini_directives,
        Some(
            ini_key_compare as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
        ),
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_ini_entries_ex(
    mut ini_entry: *const zend_ini_entry_def,
    mut module_number: ::core::ffi::c_int,
    mut module_type: ::core::ffi::c_int,
) -> zend_result {
    let mut p: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    let mut default_value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut directives: *mut HashTable = registered_zend_ini_directives;
    while !(*ini_entry).name.is_null() {
        p = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<zend_ini_entry>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<zend_ini_entry>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_ini_entry>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_ini_entry>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_ini_entry>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_ini_entry>() as size_t)
        }) as *mut zend_ini_entry;
        (*p).def = ini_entry;
        (*p).name = zend_string_init_interned.expect("non-null function pointer")(
            (*ini_entry).name,
            (*ini_entry).name_length as size_t,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*p).on_modify = (*ini_entry).on_modify;
        (*p).mh_arg1 = (*ini_entry).mh_arg1;
        (*p).mh_arg2 = (*ini_entry).mh_arg2;
        (*p).mh_arg3 = (*ini_entry).mh_arg3;
        (*p).value = ::core::ptr::null_mut::<zend_string>();
        (*p).orig_value = ::core::ptr::null_mut::<zend_string>();
        (*p).displayer = (*ini_entry).displayer;
        (*p).modifiable = (*ini_entry).modifiable;
        (*p).orig_modifiable = 0 as uint8_t;
        (*p).modified = 0 as uint8_t;
        (*p).module_number = module_number;
        if zend_hash_add_ptr(
            directives,
            (*p).name as *mut zend_string,
            p as *mut ::core::ffi::c_void,
        )
        .is_null()
        {
            if !(*p).name.is_null() {
                zend_string_release_ex((*p).name as *mut zend_string, 1 as ::core::ffi::c_int != 0);
            }
            if 1 as ::core::ffi::c_int != 0 {
                free(p as *mut ::core::ffi::c_void);
            } else {
                _efree(p as *mut ::core::ffi::c_void);
            };
            zend_unregister_ini_entries_ex(module_number, module_type);
            return FAILURE;
        }
        let mut prev_value: *mut zend_string = (*p).value;
        default_value = zend_get_configuration_directive((*p).name) as *mut zval;
        if !default_value.is_null()
            && ((*p).on_modify.is_none()
                || (*p).on_modify.expect("non-null function pointer")(
                    p,
                    (*default_value).value.str_0 as *mut zend_string,
                    (*p).mh_arg1,
                    (*p).mh_arg2,
                    (*p).mh_arg3,
                    ZEND_INI_STAGE_STARTUP,
                ) == SUCCESS as ::core::ffi::c_int)
        {
            if (*p).value == prev_value {
                (*p).value = zend_new_interned_string.expect("non-null function pointer")(
                    zend_string_copy((*default_value).value.str_0 as *mut zend_string),
                ) as *mut zend_string;
            }
        } else {
            (*p).value = (if !(*ini_entry).value.is_null() {
                zend_string_init_interned.expect("non-null function pointer")(
                    (*ini_entry).value,
                    (*ini_entry).value_length as size_t,
                    1 as ::core::ffi::c_int != 0,
                )
            } else {
                ::core::ptr::null_mut::<zend_string>()
            }) as *mut zend_string;
            if (*p).on_modify.is_some() {
                (*p).on_modify.expect("non-null function pointer")(
                    p,
                    (*p).value,
                    (*p).mh_arg1,
                    (*p).mh_arg2,
                    (*p).mh_arg3,
                    ZEND_INI_STAGE_STARTUP,
                );
            }
        }
        ini_entry = ini_entry.offset(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_ini_entries(
    mut ini_entry: *const zend_ini_entry_def,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    let mut __ht: *const HashTable = &raw mut module_registry;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    while _idx > 0 as uint32_t {
        _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            module = (*_z).value.ptr as *mut zend_module_entry;
            if (*module).module_number == module_number {
                return zend_register_ini_entries_ex(
                    ini_entry,
                    module_number,
                    (*module).type_0 as ::core::ffi::c_int,
                );
            }
        }
        _idx = _idx.wrapping_sub(1);
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_unregister_ini_entries_ex(
    mut module_number: ::core::ffi::c_int,
    mut module_type: ::core::ffi::c_int,
) {
    static mut ini_directives: *mut HashTable = ::core::ptr::null::<HashTable>() as *mut HashTable;
    if module_type == MODULE_TEMPORARY {
        ini_directives = executor_globals.ini_directives;
    } else {
        ini_directives = registered_zend_ini_directives;
    }
    zend_hash_apply_with_argument(
        ini_directives,
        Some(
            zend_remove_ini_entries
                as unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        &raw mut module_number as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_unregister_ini_entries(mut module_number: ::core::ffi::c_int) {
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    let mut __ht: *const HashTable = &raw mut module_registry;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    while _idx > 0 as uint32_t {
        _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            module = (*_z).value.ptr as *mut zend_module_entry;
            if (*module).module_number == module_number {
                zend_unregister_ini_entries_ex(
                    module_number,
                    (*module).type_0 as ::core::ffi::c_int,
                );
                return;
            }
        }
        _idx = _idx.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_alter_ini_entry(
    mut name: *mut zend_string,
    mut new_value: *mut zend_string,
    mut modify_type: ::core::ffi::c_int,
    mut stage: ::core::ffi::c_int,
) -> zend_result {
    return zend_alter_ini_entry_ex(
        name,
        new_value,
        modify_type,
        stage,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_alter_ini_entry_chars(
    mut name: *mut zend_string,
    mut value: *const ::core::ffi::c_char,
    mut value_length: size_t,
    mut modify_type: ::core::ffi::c_int,
    mut stage: ::core::ffi::c_int,
) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut new_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    new_value = zend_string_init(value, value_length, stage & ZEND_INI_STAGE_IN_REQUEST == 0)
        as *mut zend_string;
    ret = zend_alter_ini_entry_ex(
        name,
        new_value,
        modify_type,
        stage,
        0 as ::core::ffi::c_int != 0,
    );
    zend_string_release(new_value as *mut zend_string);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_alter_ini_entry_chars_ex(
    mut name: *mut zend_string,
    mut value: *const ::core::ffi::c_char,
    mut value_length: size_t,
    mut modify_type: ::core::ffi::c_int,
    mut stage: ::core::ffi::c_int,
    mut force_change: ::core::ffi::c_int,
) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut new_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    new_value = zend_string_init(value, value_length, stage & ZEND_INI_STAGE_IN_REQUEST == 0)
        as *mut zend_string;
    ret = zend_alter_ini_entry_ex(name, new_value, modify_type, stage, force_change != 0);
    zend_string_release(new_value as *mut zend_string);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_alter_ini_entry_ex(
    mut name: *mut zend_string,
    mut new_value: *mut zend_string,
    mut modify_type: ::core::ffi::c_int,
    mut stage: ::core::ffi::c_int,
    mut force_change: bool,
) -> zend_result {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    let mut duplicate: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut modifiable: uint8_t = 0;
    let mut modified: bool = false;
    ini_entry = zend_hash_find_ptr(executor_globals.ini_directives, name as *mut zend_string)
        as *mut zend_ini_entry;
    if ini_entry.is_null() {
        return FAILURE;
    }
    modifiable = (*ini_entry).modifiable;
    modified = (*ini_entry).modified != 0;
    if stage == ZEND_INI_STAGE_ACTIVATE && modify_type == ZEND_INI_SYSTEM {
        (*ini_entry).modifiable = ZEND_INI_SYSTEM as uint8_t;
    }
    if !force_change {
        if (*ini_entry).modifiable as ::core::ffi::c_int & modify_type == 0 {
            return FAILURE;
        }
    }
    if executor_globals.modified_ini_directives.is_null() {
        executor_globals.modified_ini_directives = (if 0 != 0 {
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
            executor_globals.modified_ini_directives,
            8 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if !modified {
        (*ini_entry).orig_value = (*ini_entry).value;
        (*ini_entry).orig_modifiable = modifiable;
        (*ini_entry).modified = 1 as uint8_t;
        zend_hash_add_ptr(
            executor_globals.modified_ini_directives,
            (*ini_entry).name as *mut zend_string,
            ini_entry as *mut ::core::ffi::c_void,
        );
    }
    let mut prev_value: *mut zend_string = (*ini_entry).value;
    duplicate = zend_string_copy(new_value as *mut zend_string) as *mut zend_string;
    if (*ini_entry).on_modify.is_none()
        || (*ini_entry).on_modify.expect("non-null function pointer")(
            ini_entry,
            duplicate,
            (*ini_entry).mh_arg1,
            (*ini_entry).mh_arg2,
            (*ini_entry).mh_arg3,
            stage,
        ) == SUCCESS as ::core::ffi::c_int
    {
        if modified as ::core::ffi::c_int != 0 && (*ini_entry).orig_value != prev_value {
            zend_string_release(prev_value as *mut zend_string);
        }
        if (*ini_entry).value == prev_value {
            (*ini_entry).value = duplicate;
        } else {
            zend_string_release(duplicate as *mut zend_string);
        }
    } else {
        zend_string_release(duplicate as *mut zend_string);
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_restore_ini_entry(
    mut name: *mut zend_string,
    mut stage: ::core::ffi::c_int,
) -> zend_result {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_find_ptr(executor_globals.ini_directives, name as *mut zend_string)
        as *mut zend_ini_entry;
    if ini_entry.is_null()
        || stage == ZEND_INI_STAGE_RUNTIME
            && (*ini_entry).modifiable as ::core::ffi::c_int & ZEND_INI_USER
                == 0 as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if !executor_globals.modified_ini_directives.is_null() {
        if zend_restore_ini_entry_cb(ini_entry, stage) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            zend_hash_del(
                executor_globals.modified_ini_directives,
                name as *mut zend_string,
            );
        } else {
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_register_displayer(
    mut name: *const ::core::ffi::c_char,
    mut name_length: uint32_t,
    mut displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
) -> zend_result {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_str_find_ptr(registered_zend_ini_directives, name, name_length as size_t)
        as *mut zend_ini_entry;
    if ini_entry.is_null() {
        return FAILURE;
    }
    (*ini_entry).displayer = displayer;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_long(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: ::core::ffi::c_int,
) -> zend_long {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_str_find_ptr(executor_globals.ini_directives, name, name_length)
        as *mut zend_ini_entry;
    if !ini_entry.is_null() {
        if orig != 0 && (*ini_entry).modified as ::core::ffi::c_int != 0 {
            return (if !(*ini_entry).orig_value.is_null() {
                strtoll(
                    &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                )
            } else {
                0 as ::core::ffi::c_longlong
            }) as zend_long;
        } else {
            return (if !(*ini_entry).value.is_null() {
                strtoll(
                    &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                )
            } else {
                0 as ::core::ffi::c_longlong
            }) as zend_long;
        }
    }
    return 0 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_double(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_str_find_ptr(executor_globals.ini_directives, name, name_length)
        as *mut zend_ini_entry;
    if !ini_entry.is_null() {
        if orig != 0 && (*ini_entry).modified as ::core::ffi::c_int != 0 {
            return if !(*ini_entry).orig_value.is_null() {
                zend_strtod(
                    &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                )
            } else {
                0.0f64
            };
        } else {
            return if !(*ini_entry).value.is_null() {
                zend_strtod(
                    &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                )
            } else {
                0.0f64
            };
        }
    }
    return 0.0f64;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_string_ex(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: ::core::ffi::c_int,
    mut exists: *mut bool,
) -> *mut ::core::ffi::c_char {
    let mut str: *mut zend_string = zend_ini_str_ex(name, name_length, orig != 0, exists);
    return if !str.is_null() {
        &raw mut (*str).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_string(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut str: *mut zend_string = zend_ini_str(name, name_length, orig != 0);
    return if !str.is_null() {
        &raw mut (*str).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_str_ex(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: bool,
    mut exists: *mut bool,
) -> *mut zend_string {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_str_find_ptr(executor_globals.ini_directives, name, name_length)
        as *mut zend_ini_entry;
    if !ini_entry.is_null() {
        if !exists.is_null() {
            *exists = 1 as ::core::ffi::c_int != 0;
        }
        if orig as ::core::ffi::c_int != 0 && (*ini_entry).modified as ::core::ffi::c_int != 0 {
            return if !(*ini_entry).orig_value.is_null() {
                (*ini_entry).orig_value
            } else {
                ::core::ptr::null_mut::<zend_string>()
            };
        } else {
            return if !(*ini_entry).value.is_null() {
                (*ini_entry).value
            } else {
                ::core::ptr::null_mut::<zend_string>()
            };
        }
    } else {
        if !exists.is_null() {
            *exists = 0 as ::core::ffi::c_int != 0;
        }
        return ::core::ptr::null_mut::<zend_string>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_str(
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut orig: bool,
) -> *mut zend_string {
    let mut exists: bool = 1 as ::core::ffi::c_int != 0;
    let mut return_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    return_value = zend_ini_str_ex(name, name_length, orig, &raw mut exists);
    if !exists {
        return ::core::ptr::null_mut::<zend_string>();
    } else if return_value.is_null() {
        return_value = zend_empty_string as *mut zend_string;
    }
    return return_value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_get_value(mut name: *mut zend_string) -> *mut zend_string {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    ini_entry = zend_hash_find_ptr(executor_globals.ini_directives, name as *mut zend_string)
        as *mut zend_ini_entry;
    if !ini_entry.is_null() {
        return if !(*ini_entry).value.is_null() {
            (*ini_entry).value
        } else {
            zend_empty_string as *mut zend_string
        };
    } else {
        return ::core::ptr::null_mut::<zend_string>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_parse_bool(mut str: *mut zend_string) -> bool {
    if (*str).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            (*str).len,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*str).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*str).val as *mut ::core::ffi::c_char,
                (*str).len,
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        || (*str).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*str).val as *mut ::core::ffi::c_char,
                (*str).len,
                b"on\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        return 1 as ::core::ffi::c_int != 0;
    } else {
        return atoi(&raw mut (*str).val as *mut ::core::ffi::c_char) != 0 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn zend_ini_consume_quantity_prefix(
    digits: *const ::core::ffi::c_char,
    str_end: *const ::core::ffi::c_char,
    mut base: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut digits_consumed: *const ::core::ffi::c_char = digits;
    while digits_consumed < str_end
        && zend_is_whitespace(*digits_consumed) as ::core::ffi::c_int != 0
    {
        digits_consumed = digits_consumed.offset(1);
    }
    if *digits_consumed.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '+' as i32
        || *digits_consumed.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '-' as i32
    {
        digits_consumed = digits_consumed.offset(1);
    }
    if *digits_consumed.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '0' as i32
        && *(*__ctype_b_loc())
            .offset(*digits_consumed.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        if digits_consumed.offset(1 as ::core::ffi::c_int as isize) == str_end {
            return digits_consumed;
        }
        match *digits_consumed.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            120 | 88 | 111 | 79 => {
                digits_consumed = digits_consumed.offset(2 as ::core::ffi::c_int as isize);
            }
            98 | 66 => {
                if base != 16 as ::core::ffi::c_int {
                    digits_consumed = digits_consumed.offset(2 as ::core::ffi::c_int as isize);
                }
            }
            _ => {}
        }
    }
    return digits_consumed;
}
unsafe extern "C" fn zend_ini_parse_quantity_internal(
    mut value: *mut zend_string,
    mut signed_result: zend_ini_parse_quantity_signed_result_t,
    mut errstr: *mut *mut zend_string,
) -> zend_ulong {
    let mut current_block: u64;
    let mut digits_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut str: *mut ::core::ffi::c_char = &raw mut (*value).val as *mut ::core::ffi::c_char;
    let mut str_end: *mut ::core::ffi::c_char =
        str.offset((*value).len as isize) as *mut ::core::ffi::c_char;
    let mut digits: *mut ::core::ffi::c_char = str;
    let mut overflow: bool = false_0 != 0;
    let mut factor: zend_ulong = 0;
    let mut invalid: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut interpreted: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut chr: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    while digits < str_end && zend_is_whitespace(*digits) as ::core::ffi::c_int != 0 {
        digits = digits.offset(1);
    }
    while digits < str_end
        && zend_is_whitespace(*str_end.offset(-(1 as ::core::ffi::c_int as isize)))
            as ::core::ffi::c_int
            != 0
    {
        str_end = str_end.offset(-1);
    }
    if digits == str_end {
        *errstr = ::core::ptr::null_mut::<zend_string>();
        return 0 as zend_ulong;
    }
    let mut is_negative: bool = false_0 != 0;
    if *digits.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '+' as i32 {
        digits = digits.offset(1);
    } else if *digits.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '-' as i32 {
        is_negative = true_0 != 0;
        digits = digits.offset(1);
    }
    if *(*__ctype_b_loc()).offset(*digits.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        == 0
    {
        smart_str_append_escaped(
            &raw mut invalid,
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
        );
        smart_str_0(&raw mut invalid);
        *errstr = zend_strpprintf(
            0 as size_t,
            b"Invalid quantity \"%s\": no valid leading digits, interpreting as \"0\" for backwards compatibility\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut invalid);
        return 0 as zend_ulong;
    }
    let mut base: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if *digits.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '0' as i32
        && *(*__ctype_b_loc()).offset(*digits.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        if digits.offset(1 as ::core::ffi::c_int as isize) == str_end {
            *errstr = ::core::ptr::null_mut::<zend_string>();
            return 0 as zend_ulong;
        }
        match *digits.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            103 | 71 | 109 | 77 | 107 | 75 => {}
            120 | 88 => {
                current_block = 14234671949976066605;
                match current_block {
                    6073706134879464897 => {
                        base = 2 as ::core::ffi::c_int;
                    }
                    14234671949976066605 => {
                        base = 16 as ::core::ffi::c_int;
                    }
                    8749469183344027864 => {
                        base = 8 as ::core::ffi::c_int;
                    }
                    _ => {
                        *errstr = zend_strpprintf(
                            0 as size_t,
                            b"Invalid prefix \"0%c\", interpreting as \"0\" for backwards compatibility\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *digits.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int,
                        );
                        return 0 as zend_ulong;
                    }
                }
                digits = digits.offset(2 as ::core::ffi::c_int as isize);
                if (digits == str_end
                    || digits
                        != zend_ini_consume_quantity_prefix(digits, str_end, base)
                            as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    smart_str_append_escaped(
                        &raw mut invalid,
                        &raw mut (*value).val as *mut ::core::ffi::c_char,
                        (*value).len,
                    );
                    smart_str_0(&raw mut invalid);
                    *errstr = zend_strpprintf(
                        0 as size_t,
                        b"Invalid quantity \"%s\": no digits after base prefix, interpreting as \"0\" for backwards compatibility\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                    );
                    smart_str_free(&raw mut invalid);
                    return 0 as zend_ulong;
                }
            }
            111 | 79 => {
                current_block = 8749469183344027864;
                match current_block {
                    6073706134879464897 => {
                        base = 2 as ::core::ffi::c_int;
                    }
                    14234671949976066605 => {
                        base = 16 as ::core::ffi::c_int;
                    }
                    8749469183344027864 => {
                        base = 8 as ::core::ffi::c_int;
                    }
                    _ => {
                        *errstr = zend_strpprintf(
                            0 as size_t,
                            b"Invalid prefix \"0%c\", interpreting as \"0\" for backwards compatibility\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *digits.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int,
                        );
                        return 0 as zend_ulong;
                    }
                }
                digits = digits.offset(2 as ::core::ffi::c_int as isize);
                if (digits == str_end
                    || digits
                        != zend_ini_consume_quantity_prefix(digits, str_end, base)
                            as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    smart_str_append_escaped(
                        &raw mut invalid,
                        &raw mut (*value).val as *mut ::core::ffi::c_char,
                        (*value).len,
                    );
                    smart_str_0(&raw mut invalid);
                    *errstr = zend_strpprintf(
                        0 as size_t,
                        b"Invalid quantity \"%s\": no digits after base prefix, interpreting as \"0\" for backwards compatibility\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                    );
                    smart_str_free(&raw mut invalid);
                    return 0 as zend_ulong;
                }
            }
            98 | 66 => {
                current_block = 6073706134879464897;
                match current_block {
                    6073706134879464897 => {
                        base = 2 as ::core::ffi::c_int;
                    }
                    14234671949976066605 => {
                        base = 16 as ::core::ffi::c_int;
                    }
                    8749469183344027864 => {
                        base = 8 as ::core::ffi::c_int;
                    }
                    _ => {
                        *errstr = zend_strpprintf(
                            0 as size_t,
                            b"Invalid prefix \"0%c\", interpreting as \"0\" for backwards compatibility\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *digits.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int,
                        );
                        return 0 as zend_ulong;
                    }
                }
                digits = digits.offset(2 as ::core::ffi::c_int as isize);
                if (digits == str_end
                    || digits
                        != zend_ini_consume_quantity_prefix(digits, str_end, base)
                            as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    smart_str_append_escaped(
                        &raw mut invalid,
                        &raw mut (*value).val as *mut ::core::ffi::c_char,
                        (*value).len,
                    );
                    smart_str_0(&raw mut invalid);
                    *errstr = zend_strpprintf(
                        0 as size_t,
                        b"Invalid quantity \"%s\": no digits after base prefix, interpreting as \"0\" for backwards compatibility\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                    );
                    smart_str_free(&raw mut invalid);
                    return 0 as zend_ulong;
                }
            }
            _ => {
                current_block = 346490456862978000;
                match current_block {
                    6073706134879464897 => {
                        base = 2 as ::core::ffi::c_int;
                    }
                    14234671949976066605 => {
                        base = 16 as ::core::ffi::c_int;
                    }
                    8749469183344027864 => {
                        base = 8 as ::core::ffi::c_int;
                    }
                    _ => {
                        *errstr = zend_strpprintf(
                            0 as size_t,
                            b"Invalid prefix \"0%c\", interpreting as \"0\" for backwards compatibility\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *digits.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int,
                        );
                        return 0 as zend_ulong;
                    }
                }
                digits = digits.offset(2 as ::core::ffi::c_int as isize);
                if (digits == str_end
                    || digits
                        != zend_ini_consume_quantity_prefix(digits, str_end, base)
                            as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    smart_str_append_escaped(
                        &raw mut invalid,
                        &raw mut (*value).val as *mut ::core::ffi::c_char,
                        (*value).len,
                    );
                    smart_str_0(&raw mut invalid);
                    *errstr = zend_strpprintf(
                        0 as size_t,
                        b"Invalid quantity \"%s\": no digits after base prefix, interpreting as \"0\" for backwards compatibility\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                    );
                    smart_str_free(&raw mut invalid);
                    return 0 as zend_ulong;
                }
            }
        }
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    let mut retval: zend_ulong = strtoull(digits, &raw mut digits_end, base) as zend_ulong;
    if *__errno_location() == ERANGE {
        overflow = true_0 != 0;
    } else if signed_result as ::core::ffi::c_uint
        == ZEND_INI_PARSE_QUANTITY_UNSIGNED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if is_negative {
            if retval == 1 as zend_ulong && digits_end == str_end {
                retval = -(1 as ::core::ffi::c_int) as zend_ulong;
            } else {
                overflow = true_0 != 0;
            }
        }
    } else if signed_result as ::core::ffi::c_uint
        == ZEND_INI_PARSE_QUANTITY_SIGNED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if is_negative as ::core::ffi::c_int != 0
            && retval == (ZEND_LONG_MAX as zend_ulong).wrapping_add(1 as zend_ulong)
        {
            retval = (0 as zend_ulong).wrapping_sub(retval);
        } else if (retval as zend_long) < 0 as zend_long {
            overflow = true_0 != 0;
        } else if is_negative {
            retval = (0 as zend_ulong).wrapping_sub(retval);
        }
    }
    if (digits_end == digits) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        smart_str_append_escaped(
            &raw mut invalid,
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
        );
        smart_str_0(&raw mut invalid);
        *errstr = zend_strpprintf(
            0 as size_t,
            b"Invalid quantity \"%s\": no valid leading digits, interpreting as \"0\" for backwards compatibility\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut invalid);
        return 0 as zend_ulong;
    }
    while digits_end < str_end && zend_is_whitespace(*digits_end) as ::core::ffi::c_int != 0 {
        digits_end = digits_end.offset(1);
    }
    if !(digits_end == str_end) {
        match *str_end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int {
            103 | 71 => {
                factor = ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int) as zend_ulong;
            }
            109 | 77 => {
                factor = ((1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int) as zend_ulong;
            }
            107 | 75 => {
                factor = ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as zend_ulong;
            }
            _ => {
                smart_str_append_escaped(
                    &raw mut invalid,
                    &raw mut (*value).val as *mut ::core::ffi::c_char,
                    (*value).len,
                );
                smart_str_0(&raw mut invalid);
                smart_str_append_escaped(
                    &raw mut interpreted,
                    str,
                    digits_end.offset_from(str) as ::core::ffi::c_long as size_t,
                );
                smart_str_0(&raw mut interpreted);
                smart_str_append_escaped(
                    &raw mut chr,
                    str_end.offset(-(1 as ::core::ffi::c_int as isize)),
                    1 as size_t,
                );
                smart_str_0(&raw mut chr);
                *errstr = zend_strpprintf(
                    0 as size_t,
                    b"Invalid quantity \"%s\": unknown multiplier \"%s\", interpreting as \"%s\" for backwards compatibility\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                    &raw mut (*chr.s).val as *mut ::core::ffi::c_char,
                    &raw mut (*interpreted.s).val as *mut ::core::ffi::c_char,
                );
                smart_str_free(&raw mut invalid);
                smart_str_free(&raw mut interpreted);
                smart_str_free(&raw mut chr);
                return retval;
            }
        }
        if !overflow {
            if signed_result as ::core::ffi::c_uint
                == ZEND_INI_PARSE_QUANTITY_SIGNED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut sretval: zend_long = retval as zend_long;
                if sretval > 0 as zend_long {
                    overflow =
                        retval as zend_long > ZEND_LONG_MAX as zend_long / factor as zend_long;
                } else {
                    overflow =
                        (retval as zend_long) < ZEND_LONG_MIN as zend_long / factor as zend_long;
                }
            } else {
                overflow = retval > (ZEND_ULONG_MAX as zend_ulong).wrapping_div(factor);
            }
        }
        retval = retval.wrapping_mul(factor);
        if (digits_end != str_end.offset(-(1 as ::core::ffi::c_int as isize))) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            smart_str_append_escaped(
                &raw mut invalid,
                &raw mut (*value).val as *mut ::core::ffi::c_char,
                (*value).len,
            );
            smart_str_0(&raw mut invalid);
            smart_str_append_escaped(
                &raw mut interpreted,
                str,
                digits_end.offset_from(str) as ::core::ffi::c_long as size_t,
            );
            smart_str_0(&raw mut interpreted);
            smart_str_append_escaped(
                &raw mut chr,
                str_end.offset(-(1 as ::core::ffi::c_int as isize)),
                1 as size_t,
            );
            smart_str_0(&raw mut chr);
            *errstr = zend_strpprintf(
                0 as size_t,
                b"Invalid quantity \"%s\", interpreting as \"%s%s\" for backwards compatibility\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
                &raw mut (*interpreted.s).val as *mut ::core::ffi::c_char,
                &raw mut (*chr.s).val as *mut ::core::ffi::c_char,
            );
            smart_str_free(&raw mut invalid);
            smart_str_free(&raw mut interpreted);
            smart_str_free(&raw mut chr);
            return retval;
        }
    }
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        smart_str_append_escaped(
            &raw mut invalid,
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
        );
        smart_str_0(&raw mut invalid);
        *errstr = zend_strpprintf(
            0 as size_t,
            b"Invalid quantity \"%s\": value is out of range, using overflow result for backwards compatibility\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*invalid.s).val as *mut ::core::ffi::c_char,
        );
        smart_str_free(&raw mut invalid);
        smart_str_free(&raw mut interpreted);
        smart_str_free(&raw mut chr);
        return retval;
    }
    *errstr = ::core::ptr::null_mut::<zend_string>();
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_parse_quantity(
    mut value: *mut zend_string,
    mut errstr: *mut *mut zend_string,
) -> zend_long {
    return zend_ini_parse_quantity_internal(value, ZEND_INI_PARSE_QUANTITY_SIGNED, errstr)
        as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_parse_uquantity(
    mut value: *mut zend_string,
    mut errstr: *mut *mut zend_string,
) -> zend_ulong {
    return zend_ini_parse_quantity_internal(value, ZEND_INI_PARSE_QUANTITY_UNSIGNED, errstr);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_parse_quantity_warn(
    mut value: *mut zend_string,
    mut setting: *mut zend_string,
) -> zend_long {
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zend_long = zend_ini_parse_quantity(value, &raw mut errstr);
    if !errstr.is_null() {
        zend_error(
            E_WARNING,
            b"Invalid \"%s\" setting. %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*setting).val as *mut ::core::ffi::c_char,
            &raw mut (*errstr).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(errstr as *mut zend_string);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_parse_uquantity_warn(
    mut value: *mut zend_string,
    mut setting: *mut zend_string,
) -> zend_ulong {
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zend_ulong = zend_ini_parse_uquantity(value, &raw mut errstr);
    if !errstr.is_null() {
        zend_error(
            E_WARNING,
            b"Invalid \"%s\" setting. %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*setting).val as *mut ::core::ffi::c_char,
            &raw mut (*errstr).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(errstr as *mut zend_string);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_boolean_displayer_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: ::core::ffi::c_int = 0;
    let mut tmp_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if type_0 == ZEND_INI_DISPLAY_ORIG && (*ini_entry).modified as ::core::ffi::c_int != 0 {
        tmp_value = if !(*ini_entry).orig_value.is_null() {
            (*ini_entry).orig_value
        } else {
            ::core::ptr::null_mut::<zend_string>()
        };
    } else if !(*ini_entry).value.is_null() {
        tmp_value = (*ini_entry).value;
    } else {
        tmp_value = ::core::ptr::null_mut::<zend_string>();
    }
    if !tmp_value.is_null() {
        value = zend_ini_parse_bool(tmp_value) as ::core::ffi::c_int;
    } else {
        value = 0 as ::core::ffi::c_int;
    }
    if value != 0 {
        zend_write.expect("non-null function pointer")(
            b"On\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"On\0" as *const u8 as *const ::core::ffi::c_char),
        );
    } else {
        zend_write.expect("non-null function pointer")(
            b"Off\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"Off\0" as *const u8 as *const ::core::ffi::c_char),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ini_color_displayer_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if type_0 == ZEND_INI_DISPLAY_ORIG && (*ini_entry).modified as ::core::ffi::c_int != 0 {
        value = &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
    } else if !(*ini_entry).value.is_null() {
        value = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !value.is_null() {
        if zend_uv.html_errors {
            zend_printf.expect("non-null function pointer")(
                b"<span style=\"color: %s\">%s</span>\0" as *const u8 as *const ::core::ffi::c_char,
                value,
                value,
            );
        } else {
            zend_write.expect("non-null function pointer")(value, strlen(value));
        }
    } else if zend_uv.html_errors {
        zend_write.expect("non-null function pointer")(
            b"<i>no value</i>\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"<i>no value</i>\0" as *const u8 as *const ::core::ffi::c_char),
        );
    } else {
        zend_write.expect("non-null function pointer")(
            b"no value\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"no value\0" as *const u8 as *const ::core::ffi::c_char),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn display_link_numbers(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if type_0 == ZEND_INI_DISPLAY_ORIG && (*ini_entry).modified as ::core::ffi::c_int != 0 {
        value = &raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char;
    } else if !(*ini_entry).value.is_null() {
        value = &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !value.is_null() {
        if atoi(value) == -(1 as ::core::ffi::c_int) {
            zend_write.expect("non-null function pointer")(
                b"Unlimited\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"Unlimited\0" as *const u8 as *const ::core::ffi::c_char),
            );
        } else {
            zend_printf.expect("non-null function pointer")(
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                value,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateBool(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut bool =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut bool;
    *p = zend_ini_parse_bool(new_value);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateLong(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    *p = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateLongGEZero(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if tmp < 0 as zend_long {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    *p = tmp;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateReal(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut ::core::ffi::c_double = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut ::core::ffi::c_double;
    *p = zend_strtod(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateString(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut *mut ::core::ffi::c_char = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut ::core::ffi::c_char;
    *p = if !new_value.is_null() {
        &raw mut (*new_value).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateStringUnempty(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !new_value.is_null()
        && *(&raw mut (*new_value).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize)
            == 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut *mut ::core::ffi::c_char = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut ::core::ffi::c_char;
    *p = if !new_value.is_null() {
        &raw mut (*new_value).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateStr(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut *mut zend_string = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut zend_string;
    *p = new_value;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn OnUpdateStrNotEmpty(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !new_value.is_null() && (*new_value).len == 0 as size_t {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut *mut zend_string = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut zend_string;
    *p = new_value;
    return SUCCESS as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if !(*str).s.is_null() {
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
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
