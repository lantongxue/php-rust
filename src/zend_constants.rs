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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_visibility_string(fn_flags: uint32_t) -> *mut ::core::ffi::c_char;
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn zend_update_class_constant(
        c: *mut zend_class_constant,
        name: *const zend_string,
        scope: *mut zend_class_entry,
    ) -> zend_result;
    fn zend_separate_class_constants_table(class_type: *mut zend_class_entry) -> *mut HashTable;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_new_interned_string: zend_new_interned_string_func_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_known_strings: *mut *mut zend_string;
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
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_internal_ptr_dtor(zvalue: *mut zval);
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_called_scope(ex: *mut zend_execute_data) -> *mut zend_class_entry;
    fn zend_deprecated_class_constant(
        c: *const zend_class_constant,
        constant_name: *const zend_string,
    );
    fn zend_deprecated_constant(c: *const zend_constant, constant_name: *const zend_string);
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_fetch_class(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_get_attribute_str(
        attributes: *mut HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zend_attribute;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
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
pub type intptr_t = isize;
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
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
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
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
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
pub type zend_ini_entry = _zend_ini_entry;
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
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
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
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
        // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SILENT: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
static mut zend_vm_kind_name: [*const ::core::ffi::c_char; 6] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"ZEND_VM_KIND_CALL\0" as *const u8 as *const ::core::ffi::c_char,
    b"ZEND_VM_KIND_SWITCH\0" as *const u8 as *const ::core::ffi::c_char,
    b"ZEND_VM_KIND_GOTO\0" as *const u8 as *const ::core::ffi::c_char,
    b"ZEND_VM_KIND_HYBRID\0" as *const u8 as *const ::core::ffi::c_char,
    b"ZEND_VM_KIND_TAILCALL\0" as *const u8 as *const ::core::ffi::c_char,
];
#[inline(always)]
unsafe extern "C" fn zend_class_constants_table(mut ce: *mut zend_class_entry) -> *mut HashTable {
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_CONSTANTS as uint32_t)
        && crate::zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if crate::zend_type_core::ptr_is_present(mutable_data.is_null()) && crate::zend_type_core::ptr_is_present((*mutable_data).constants_table.is_null()) {
            return (*mutable_data).constants_table;
        } else {
            return zend_separate_class_constants_table(ce);
        }
    } else {
        return &raw mut (*ce).constants_table;
    };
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
    } else if false {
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
    if (if false {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null())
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
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_release(mut array: *mut zend_array) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_hash_destroy(array as *mut HashTable);
            if zval_gc_flags((*array).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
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
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero()
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
pub const CONST_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const CONST_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const CONST_RECURSIVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_special_const(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zend_constant {
    // pure-Rust line: lookup decisions in forbid zend_type_core.
    if crate::zend_type_core::special_const_len_gate(name_len) {
        return _zend_get_special_const(name, name_len);
    }
    return ::core::ptr::null_mut::<zend_constant>();
}
pub const IS_CONSTANT_VISITED_MARK: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
static mut null_const: *mut zend_constant =
    ::core::ptr::null::<zend_constant>() as *mut zend_constant;
static mut false_const: *mut zend_constant =
    ::core::ptr::null::<zend_constant>() as *mut zend_constant;
static mut true_const: *mut zend_constant =
    ::core::ptr::null::<zend_constant>() as *mut zend_constant;
#[no_mangle]
pub unsafe extern "C" fn free_zend_constant(mut zv: *mut zval) {
    let mut c: *mut zend_constant = (*zv).value.ptr as *mut zend_constant;
    if !crate::zend_type_core::const_is_persistent((*c).value.u2.constant_flags) {
        zval_ptr_dtor_nogc(&raw mut (*c).value);
        if crate::zend_type_core::ptr_is_present((*c).name.is_null()) {
            zend_string_release_ex((*c).name as *mut zend_string, false);
        }
        if crate::zend_type_core::ptr_is_present((*c).filename.is_null()) {
            zend_string_release_ex(
                (*c).filename as *mut zend_string,
                false,
            );
        }
        if crate::zend_type_core::ptr_is_present((*c).attributes.is_null()) {
            zend_hash_release((*c).attributes as *mut zend_array);
        }
        _efree(c as *mut ::core::ffi::c_void);
    } else {
        zval_internal_ptr_dtor(&raw mut (*c).value);
        if crate::zend_type_core::ptr_is_present((*c).name.is_null()) {
            zend_string_release_ex((*c).name as *mut zend_string, true);
        }
        if crate::zend_type_core::ptr_is_present((*c).filename.is_null()) {
            zend_string_release_ex(
                (*c).filename as *mut zend_string,
                true,
            );
        }
        if crate::zend_type_core::ptr_is_present((*c).attributes.is_null()) {
            zend_hash_release((*c).attributes as *mut zend_array);
        }
        free(c as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn clean_module_constant(
    mut el: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut c: *mut zend_constant = (*el).value.ptr as *mut zend_constant;
    let mut module_number: ::core::ffi::c_int = *(arg as *mut ::core::ffi::c_int);
    if crate::zend_type_core::const_module_matches((*c).value.u2.constant_flags, module_number) {
        return ZEND_HASH_APPLY_REMOVE;
    } else {
        return ZEND_HASH_APPLY_KEEP;
    };
}
#[no_mangle]
pub unsafe extern "C" fn clean_module_constants(mut module_number: ::core::ffi::c_int) {
    zend_hash_apply_with_argument(
        executor_globals.zend_constants,
        Some(
            clean_module_constant
                as unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        &raw mut module_number as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_constants() {
    executor_globals.zend_constants =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    _zend_hash_init(
        executor_globals.zend_constants,
        128 as uint32_t,
        Some(free_zend_constant as unsafe extern "C" fn(*mut zval) -> ()),
        true,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_standard_constants() {
    register_zend_constants_symbols(0 as ::core::ffi::c_int);
    true_const = zend_hash_str_find_ptr(
        executor_globals.zend_constants,
        b"TRUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_constant;
    false_const = zend_hash_str_find_ptr(
        executor_globals.zend_constants,
        b"FALSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_constant;
    null_const = zend_hash_str_find_ptr(
        executor_globals.zend_constants,
        b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_constant;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_null_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    let mut c: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    c.value.u1.type_info = IS_NULL as uint32_t;
    c.value.u2.constant_flags =
        crate::zend_type_core::const_flags_pack(flags, module_number);
    c.name = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    return zend_register_constant(&raw mut c);
}
// Round 620: existing-constant lookup for the fast path.
unsafe fn fast_existing_constant(
    name: *const ::core::ffi::c_char,
    name_len: size_t,
) -> *mut zend_constant {
    if name_len > 255 {
        return ::core::ptr::null_mut();
    }
    let mut buf = [0u8; 256];
    let mut last_slash: Option<usize> = None;
    for i in 0..name_len {
        let b = *name.add(i) as u8;
        if b == b'\\' {
            last_slash = Some(i);
        }
        buf[i] = b;
    }
    if let Some(slash) = last_slash {
        for b in buf.iter_mut().take(slash) {
            *b = b.to_ascii_lowercase();
        }
    }
    zend_hash_str_find_ptr(
        executor_globals.zend_constants,
        buf.as_ptr() as *const ::core::ffi::c_char,
        name_len,
    ) as *mut zend_constant
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_bool_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut bval: bool,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        return fast_existing_constant(name, name_len);
    }
    let mut c: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    c.value.u1.type_info = crate::zend_type_core::const_bool_type(bval) as uint32_t;
    c.value.u2.constant_flags =
        crate::zend_type_core::const_flags_pack(flags, module_number);
    c.name = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    return zend_register_constant(&raw mut c);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_long_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut lval: zend_long,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        return fast_existing_constant(name, name_len);
    }
    let mut c: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut __z: *mut zval = &raw mut c.value;
    (*__z).value.lval = lval;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    c.value.u2.constant_flags =
        crate::zend_type_core::const_flags_pack(flags, module_number);
    c.name = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    return zend_register_constant(&raw mut c);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_double_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut dval: ::core::ffi::c_double,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        return fast_existing_constant(name, name_len);
    }
    let mut c: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut __z: *mut zval = &raw mut c.value;
    (*__z).value.dval = dval;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    c.value.u2.constant_flags =
        crate::zend_type_core::const_flags_pack(flags, module_number);
    c.name = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    return zend_register_constant(&raw mut c);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_stringl_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut strval: *const ::core::ffi::c_char,
    mut strlen_0: size_t,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        return fast_existing_constant(name, name_len);
    }
    let mut c: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut __z: *mut zval = &raw mut c.value;
    let mut __s: *mut zend_string = zend_string_init_interned.expect("non-null function pointer")(
        strval,
        strlen_0,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        crate::zend_type_core::const_string_type_info(zval_gc_flags((*__s).gc.u.type_info));
    c.value.u2.constant_flags =
        crate::zend_type_core::const_flags_pack(flags, module_number);
    c.name = zend_string_init_interned.expect("non-null function pointer")(
        name,
        name_len,
        crate::zend_type_core::const_flags_persistent_arg(flags),
    ) as *mut zend_string;
    return zend_register_constant(&raw mut c);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_string_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut strval: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        return fast_existing_constant(name, name_len);
    }
    return zend_register_stringl_constant(
        name,
        name_len,
        strval,
        strlen(strval),
        flags,
        module_number,
    );
}
unsafe extern "C" fn zend_get_halt_offset_constant(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zend_constant {
    let mut c: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
    static mut haltoff: [::core::ffi::c_char; 25] = unsafe {
        ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"__COMPILER_HALT_OFFSET__\0",
        )
    };
    if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) {
        return ::core::ptr::null_mut::<zend_constant>();
    } else if crate::zend_type_core::is_halt_offset_name(
        ::core::slice::from_raw_parts(name as *const u8, name_len),
    )    {
        let mut cfilename: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut haltname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut clen: size_t = 0;
        cfilename = zend_get_executed_filename();
        clen = strlen(cfilename);
        haltname = zend_mangle_property_name(
            &raw const haltoff as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
            cfilename,
            clen,
            false,
        );
        c = zend_hash_find_ptr(
            executor_globals.zend_constants,
            haltname as *mut zend_string,
        ) as *mut zend_constant;
        zend_string_efree(haltname as *mut zend_string);
        return c;
    } else {
        return ::core::ptr::null_mut::<zend_constant>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn _zend_get_special_const(
    mut name: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_constant {
    // pure-Rust line: name classification in forbid zend_type_core.
    match crate::zend_type_core::special_const_kind(::core::slice::from_raw_parts(
        name as *const u8,
        len,
    )) {
        crate::zend_type_core::SpecialConst::Null => null_const,
        crate::zend_type_core::SpecialConst::True => true_const,
        crate::zend_type_core::SpecialConst::False => false_const,
        crate::zend_type_core::SpecialConst::None => {
            ::core::ptr::null_mut::<zend_constant>()
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_verify_const_access(
    mut c: *mut zend_class_constant,
    mut scope: *mut zend_class_entry,
) -> bool {
    // pure-Rust line: access decision in forbid zend_type_core.
    match crate::zend_type_core::const_access_decision((*c).value.u2.constant_flags) {
        crate::zend_type_core::ConstAccess::Public => true,
        crate::zend_type_core::ConstAccess::Private => (*c).ce == scope,
        crate::zend_type_core::ConstAccess::Protected => zend_check_protected((*c).ce, scope),
    }
}
#[no_mangle]
unsafe extern "C" fn zend_get_constant_str_impl(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zend_constant {
    let mut c: *mut zend_constant =
        zend_hash_str_find_ptr(executor_globals.zend_constants, name, name_len)
            as *mut zend_constant;
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return c;
    }
    c = zend_get_halt_offset_constant(name, name_len);
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return c;
    }
    return zend_get_special_const(name, name_len);
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_constant_str(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zval {
    let mut c: *mut zend_constant = zend_get_constant_str_impl(name, name_len);
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return &raw mut (*c).value;
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_constant_ptr(mut name: *mut zend_string) -> *mut zend_constant {
    let mut c: *mut zend_constant =
        zend_hash_find_ptr(executor_globals.zend_constants, name as *mut zend_string)
            as *mut zend_constant;
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return c;
    }
    c = zend_get_halt_offset_constant(
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        (*name).len,
    );
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return c;
    }
    return zend_get_special_const(
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        (*name).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_constant(mut name: *mut zend_string) -> *mut zval {
    let mut c: *mut zend_constant = zend_get_constant_ptr(name);
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        return &raw mut (*c).value;
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_class_constant_ex(
    mut class_name: *mut zend_string,
    mut constant_name: *mut zend_string,
    mut scope: *mut zend_class_entry,
    mut flags: uint32_t,
) -> *mut zval {
    let mut current_block: u64;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut ret_constant: *mut zval = ::core::ptr::null_mut::<zval>();
    if zstr_has_ce_cache(class_name) {
        ce = if false
            || ((zend_gc_refcount(&raw mut (*class_name).gc).wrapping_sub(1 as uint32_t) as usize)
                .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset(zend_gc_refcount(&raw mut (*class_name).gc) as isize)
                as *mut *mut ::core::ffi::c_void as *mut *mut zend_class_entry)
        } else {
            ::core::ptr::null_mut::<zend_class_entry>()
        };
        if crate::zend_type_core::ptr_is_absent(ce.is_null()) {
            ce = zend_fetch_class(class_name, flags);
        }
        current_block = 14401909646449704462;
    }
    else {
        let kind = crate::zend_type_core::class_const_name_kind(
            (*class_name).len as u64,
            || {
                zend_binary_strcasecmp(
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    (*class_name).len,
                    &raw mut (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).val
                        as *mut ::core::ffi::c_char,
                    (**zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)).len,
                )
            },
            || {
                zend_binary_strcasecmp(
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    (*class_name).len,
                    &raw mut (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize))
                        .val as *mut ::core::ffi::c_char,
                    (**zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)).len,
                )
            },
            || {
                zend_binary_strcasecmp(
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    (*class_name).len,
                    &raw mut (**zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize))
                        .val as *mut ::core::ffi::c_char,
                    (**zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize)).len,
                )
            },
        );
        let has_parent = crate::zend_type_core::ptr_is_present(scope.is_null())
            && crate::zend_type_core::ptr_is_present((*scope).c2rust_unnamed.parent.is_null());
        let called = if kind == crate::zend_type_core::ClassConstName::StaticScope {
            zend_get_called_scope(executor_globals.current_execute_data as *mut zend_execute_data)
        } else {
            ::core::ptr::null_mut::<zend_class_entry>()
        };
        match crate::zend_type_core::class_const_scope_decision(
            kind,
            crate::zend_type_core::ptr_is_present(scope.is_null()),
            has_parent,
            crate::zend_type_core::ptr_is_present(called.is_null()),
        ) {
            crate::zend_type_core::ClassConstScope::UseScope => {
                ce = scope;
                current_block = 14401909646449704462;
            }
            crate::zend_type_core::ClassConstScope::UseParent => {
                ce = (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
                current_block = 14401909646449704462;
            }
            crate::zend_type_core::ClassConstScope::UseCalled => {
                if kind == crate::zend_type_core::ClassConstName::StaticScope {
                    ce = called;
                } else {
                    ce = zend_fetch_class(class_name, flags);
                }
                current_block = 14401909646449704462;
            }
            crate::zend_type_core::ClassConstScope::NoScopeSelf => {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::class_const_no_scope_self_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                current_block = 16840001139917884514;
            }
            crate::zend_type_core::ClassConstScope::NoScopeParent => {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::class_const_no_scope_parent_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                current_block = 16840001139917884514;
            }
            crate::zend_type_core::ClassConstScope::NoParent => {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::class_const_no_parent_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                current_block = 16840001139917884514;
            }
            crate::zend_type_core::ClassConstScope::NoCalledScope => {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::class_const_no_scope_static_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                current_block = 16840001139917884514;
            }
        }
    }
    match current_block {
        14401909646449704462 => {
            if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                c = zend_hash_find_ptr(
                    zend_class_constants_table(ce),
                    constant_name as *mut zend_string,
                ) as *mut zend_class_constant;
                match crate::zend_type_core::class_const_outcome(
                    crate::zend_type_core::ptr_is_absent(c.is_null()),
                    crate::zend_type_core::ptr_is_present(c.is_null()) && zend_verify_const_access(c, scope),
                    crate::zend_type_core::ce_is_trait((*ce).ce_flags),
                    flags,
                ) {
                    crate::zend_type_core::ClassConstOutcome::UndefinedThrow => {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            crate::zend_type_core::class_const_undefined_format().as_ptr()
                                as *const ::core::ffi::c_char,
                            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                            &raw mut (*constant_name).val as *mut ::core::ffi::c_char,
                        );
                        current_block = 16840001139917884514;
                    }
                    crate::zend_type_core::ClassConstOutcome::UndefinedSilent => {
                        ret_constant = ::core::ptr::null_mut::<zval>();
                        current_block = 10095721787123848864;
                    }
                    crate::zend_type_core::ClassConstOutcome::AccessThrow => {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            crate::zend_type_core::class_const_access_format().as_ptr()
                                as *const ::core::ffi::c_char,
                            zend_visibility_string((*c).value.u2.constant_flags),
                            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                            &raw mut (*constant_name).val as *mut ::core::ffi::c_char,
                        );
                        current_block = 16840001139917884514;
                    }
                    crate::zend_type_core::ClassConstOutcome::AccessSilent
                    | crate::zend_type_core::ClassConstOutcome::TraitSilent => {
                        current_block = 16840001139917884514;
                    }
                    crate::zend_type_core::ClassConstOutcome::TraitThrow => {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            crate::zend_type_core::class_const_trait_format().as_ptr()
                                as *const ::core::ffi::c_char,
                            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                            &raw mut (*constant_name).val as *mut ::core::ffi::c_char,
                        );
                        current_block = 16840001139917884514;
                    }
                    crate::zend_type_core::ClassConstOutcome::Proceed => {
                    if crate::zend_type_core::class_const_deprecated_decision(
                        (*c).value.u2.constant_flags,
                        flags,
                    ) == crate::zend_type_core::ClassConstDeprecated::Notice
                    {
                        {
                            if crate::zend_type_core::class_const_deprecated_toggles_recursive(
                                (*(*c).ce).type_0 as ::core::ffi::c_int,
                            ) {
                                (*c).value.u2.constant_flags |= CONST_RECURSIVE as uint32_t;
                            }
                            zend_deprecated_class_constant(c, constant_name);
                            if crate::zend_type_core::class_const_deprecated_toggles_recursive(
                                (*(*c).ce).type_0 as ::core::ffi::c_int,
                            ) {
                                (*c).value.u2.constant_flags &= !CONST_RECURSIVE as uint32_t;
                            }
                            if crate::zend_type_core::class_const_deprecated_aborts(
                                crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
                            ) {
                                current_block = 16840001139917884514;
                            } else {
                                current_block = 14220266465818359136;
                            }
                        }
                    } else {
                        current_block = 14220266465818359136;
                    }
                    match current_block {
                        16840001139917884514 => {}
                        _ => {
                            ret_constant = &raw mut (*c).value;
                            current_block = 10095721787123848864;
                        }
                    }
                }
                }
            } else {
                current_block = 10095721787123848864;
            }
            match current_block {
                16840001139917884514 => {}
                _ => {
                    if crate::zend_type_core::class_const_ast_decision(
                        crate::zend_type_core::ptr_is_absent(ret_constant.is_null()),
                        if crate::zend_type_core::ptr_is_absent(ret_constant.is_null()) {
                            0
                        } else {
                            zval_get_type(ret_constant) as ::core::ffi::c_int
                        },
                        if crate::zend_type_core::ptr_is_absent(ret_constant.is_null()) {
                            0
                        } else {
                            (*ret_constant).u2.constant_flags
                        },
                    ) != crate::zend_type_core::ClassConstAst::NotAst
                    {
                        let mut ret: zend_result = SUCCESS;
                        if crate::zend_type_core::class_const_ast_decision(
                            crate::zend_type_core::ptr_is_absent(ret_constant.is_null()),
                            zval_get_type(ret_constant) as ::core::ffi::c_int,
                            (*ret_constant).u2.constant_flags,
                        ) == crate::zend_type_core::ClassConstAst::SelfReferencing
                        {
                            zend_throw_error(
                                ::core::ptr::null_mut::<zend_class_entry>(),
                                crate::zend_type_core::class_const_self_referencing_format()
                                    .as_ptr() as *const ::core::ffi::c_char,
                                &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                                &raw mut (*constant_name).val as *mut ::core::ffi::c_char,
                            );
                            ret_constant = ::core::ptr::null_mut::<zval>();
                        } else {
                            (*ret_constant).u2.constant_flags |=
                                IS_CONSTANT_VISITED_MARK as uint32_t;
                            ret = zend_update_class_constant(c, constant_name, (*c).ce);
                            (*ret_constant).u2.constant_flags &=
                                !IS_CONSTANT_VISITED_MARK as uint32_t;
                            if crate::zend_type_core::class_const_ast_update_failed(
                                ret as ::core::ffi::c_int,
                            ) {
                                ret_constant = ::core::ptr::null_mut::<zval>();
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    return ret_constant;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_constant_ex(
    mut cname: *mut zend_string,
    mut scope: *mut zend_class_entry,
    mut flags: uint32_t,
) -> *mut zval {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut c: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
    let mut colon: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut name: *const ::core::ffi::c_char = &raw mut (*cname).val as *mut ::core::ffi::c_char;
    let mut name_len: size_t = (*cname).len;
    if crate::zend_type_core::const_name_strip_leading_backslash(
        *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
    ) {
        name = name.offset(1 as ::core::ffi::c_int as isize);
        name_len = name_len.wrapping_sub(1 as size_t);
        cname = ::core::ptr::null_mut::<zend_string>();
    }
    colon = zend_memrchr(name as *const ::core::ffi::c_void, ':' as i32, name_len)
        as *const ::core::ffi::c_char;
    if crate::zend_type_core::const_name_split(
        crate::zend_type_core::ptr_is_present(colon.is_null()),
        crate::zend_type_core::ptr_is_present(colon.is_null()) && colon > name,
        crate::zend_type_core::ptr_is_present(colon.is_null())
            && colon > name
            && *colon.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == ':' as i32,
        false,
    ) == crate::zend_type_core::ConstNameSplit::ClassConst
    {
        let (mut class_name_len, mut const_name_len) =
            crate::zend_type_core::const_class_split_lens(
                colon.offset_from(name) as i64,
                name_len as u64,
            );
        let mut const_name_len: size_t = const_name_len as size_t;
        let mut constant_name: *mut zend_string = zend_string_init(
            colon.offset(1 as ::core::ffi::c_int as isize),
            const_name_len,
            false,
        ) as *mut zend_string;
        let mut class_name: *mut zend_string = zend_string_init_interned
            .expect("non-null function pointer")(
            name,
            class_name_len as size_t,
            false,
        ) as *mut zend_string;
        let mut ret_constant: *mut zval =
            zend_get_class_constant_ex(class_name, constant_name, scope, flags);
        zend_string_release_ex(class_name as *mut zend_string, false);
        zend_string_efree(constant_name as *mut zend_string);
        return ret_constant;
    }
    colon = zend_memrchr(name as *const ::core::ffi::c_void, '\\' as i32, name_len)
        as *const ::core::ffi::c_char;
    if crate::zend_type_core::const_name_split(false, false, false, crate::zend_type_core::ptr_is_present(colon.is_null()))
        == crate::zend_type_core::ConstNameSplit::Namespaced
    {
        let (mut prefix_len, const_name_len_0, lcname_len_0, use_heap_0) =
            crate::zend_type_core::const_namespace_lens(
                colon.offset_from(name) as i64,
                name_len as u64,
            );
        let mut const_name_len_0: size_t = const_name_len_0 as size_t;
        let mut constant_name_0: *const ::core::ffi::c_char =
            colon.offset(1 as ::core::ffi::c_int as isize);
        let mut lcname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut lcname_len: size_t = 0;
        let mut use_heap: bool = false;
        lcname_len = lcname_len_0 as size_t;
        use_heap = use_heap_0;
        lcname = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
            if false {
                if lcname_len.wrapping_add(1 as size_t) <= 8 as size_t {
                    _emalloc_8()
                } else if lcname_len.wrapping_add(1 as size_t) <= 16 as size_t {
                    _emalloc_16()
                } else if lcname_len.wrapping_add(1 as size_t) <= 24 as size_t {
                    _emalloc_24()
                } else if lcname_len.wrapping_add(1 as size_t) <= 32 as size_t {
                    _emalloc_32()
                } else if lcname_len.wrapping_add(1 as size_t) <= 40 as size_t {
                    _emalloc_40()
                } else if lcname_len.wrapping_add(1 as size_t) <= 48 as size_t {
                    _emalloc_48()
                } else if lcname_len.wrapping_add(1 as size_t) <= 56 as size_t {
                    _emalloc_56()
                } else if lcname_len.wrapping_add(1 as size_t) <= 64 as size_t {
                    _emalloc_64()
                } else if lcname_len.wrapping_add(1 as size_t) <= 80 as size_t {
                    _emalloc_80()
                } else if lcname_len.wrapping_add(1 as size_t) <= 96 as size_t {
                    _emalloc_96()
                } else if lcname_len.wrapping_add(1 as size_t) <= 112 as size_t {
                    _emalloc_112()
                } else if lcname_len.wrapping_add(1 as size_t) <= 128 as size_t {
                    _emalloc_128()
                } else if lcname_len.wrapping_add(1 as size_t) <= 160 as size_t {
                    _emalloc_160()
                } else if lcname_len.wrapping_add(1 as size_t) <= 192 as size_t {
                    _emalloc_192()
                } else if lcname_len.wrapping_add(1 as size_t) <= 224 as size_t {
                    _emalloc_224()
                } else if lcname_len.wrapping_add(1 as size_t) <= 256 as size_t {
                    _emalloc_256()
                } else if lcname_len.wrapping_add(1 as size_t) <= 320 as size_t {
                    _emalloc_320()
                } else if lcname_len.wrapping_add(1 as size_t) <= 384 as size_t {
                    _emalloc_384()
                } else if lcname_len.wrapping_add(1 as size_t) <= 448 as size_t {
                    _emalloc_448()
                } else if lcname_len.wrapping_add(1 as size_t) <= 512 as size_t {
                    _emalloc_512()
                } else if lcname_len.wrapping_add(1 as size_t) <= 640 as size_t {
                    _emalloc_640()
                } else if lcname_len.wrapping_add(1 as size_t) <= 768 as size_t {
                    _emalloc_768()
                } else if lcname_len.wrapping_add(1 as size_t) <= 896 as size_t {
                    _emalloc_896()
                } else if lcname_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                    _emalloc_1024()
                } else if lcname_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                    _emalloc_1280()
                } else if lcname_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                    _emalloc_1536()
                } else if lcname_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                    _emalloc_1792()
                } else if lcname_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                    _emalloc_2048()
                } else if lcname_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                    _emalloc_2560()
                } else if lcname_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                    _emalloc_3072()
                } else if lcname_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(lcname_len.wrapping_add(1 as size_t))
                } else {
                    _emalloc_huge(lcname_len.wrapping_add(1 as size_t))
                }
            } else {
                _emalloc(lcname_len.wrapping_add(1 as size_t))
            }
        } else {
            alloca_allocations.push(::std::vec::from_elem(
                0,
                lcname_len.wrapping_add(1 as size_t) as usize,
            ));
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut ::core::ffi::c_char;
        zend_str_tolower_copy(lcname, name, prefix_len as size_t);
        *lcname.offset(prefix_len as isize) = '\\' as i32 as ::core::ffi::c_char;
        memcpy(
            lcname
                .offset(prefix_len as isize)
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            constant_name_0 as *const ::core::ffi::c_void,
            const_name_len_0.wrapping_add(1 as size_t),
        );
        c = zend_hash_str_find_ptr(executor_globals.zend_constants, lcname, lcname_len)
            as *mut zend_constant;
        if use_heap {
            _efree(lcname as *mut ::core::ffi::c_void);
        }
        if crate::zend_type_core::const_unqualified_fallback(crate::zend_type_core::ptr_is_absent(c.is_null()), flags) {
            c = zend_get_constant_str_impl(constant_name_0, const_name_len_0);
        }
    } else if crate::zend_type_core::const_plain_lookup(crate::zend_type_core::ptr_is_absent(cname.is_null()))
        == crate::zend_type_core::ConstPlainLookup::ByPtr
    {
        c = zend_get_constant_ptr(cname);
    } else {
        c = zend_get_constant_str_impl(name, name_len);
    }
    if crate::zend_type_core::ptr_is_absent(c.is_null()) {
        if crate::zend_type_core::const_undefined_throws(crate::zend_type_core::ptr_is_absent(c.is_null()), flags) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                crate::zend_type_core::const_undefined_format().as_ptr()
                    as *const ::core::ffi::c_char,
                name,
            );
        }
        return ::core::ptr::null_mut::<zval>();
    }
    if crate::zend_type_core::const_deprecated_decision(flags, (*c).value.u2.constant_flags)
        == crate::zend_type_core::ConstDeprecated::Notice
    {
        {
            (*c).value.u2.constant_flags |= CONST_RECURSIVE as uint32_t;
            zend_deprecated_constant(c, (*c).name);
            (*c).value.u2.constant_flags &= !CONST_RECURSIVE as uint32_t;
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null())
            {
                return ::core::ptr::null_mut::<zval>();
            }
        }
    }
    return &raw mut (*c).value;
}
unsafe extern "C" fn zend_hash_add_constant(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut c: *mut zend_constant,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut copy: *mut zend_constant = (if crate::zend_type_core::const_is_persistent(
        (*c).value.u2.constant_flags,
    ) {
        __zend_malloc(::core::mem::size_of::<zend_constant>() as size_t)
    } else if false {
        if ::core::mem::size_of::<zend_constant>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_constant>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_constant>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_constant>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_constant>() as size_t)
    }) as *mut zend_constant;
    memcpy(
        copy as *mut ::core::ffi::c_void,
        c as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_constant>() as size_t,
    );
    ret = zend_hash_add_ptr(
        ht,
        key as *mut zend_string,
        copy as *mut ::core::ffi::c_void,
    );
    if crate::zend_type_core::ptr_is_absent(ret.is_null()) {
        if crate::zend_type_core::const_is_persistent((*c).value.u2.constant_flags) {
            free(copy as *mut ::core::ffi::c_void);
        } else {
            _efree(copy as *mut ::core::ffi::c_void);
        };
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_constant(mut c: *mut zend_constant) -> *mut zend_constant {
    if crate::harness::fast_registration() {
        // Round 620: the constants table was restored from the
        // module-startup snapshot; return the existing entry
        // (keys are the name with the namespace part lowercased,
        // or the name verbatim when there is no namespace).
        let name = (*c).name;
        let len = (*name).len;
        let mut buf = [0u8; 256];
        let mut last_slash: Option<usize> = None;
        for i in 0..len.min(256) {
            let b = *(&raw mut (*name).val as *mut u8).add(i);
            if b == b'\\' {
                last_slash = Some(i);
            }
            buf[i] = b;
        }
        if let Some(slash) = last_slash {
            for b in buf.iter_mut().take(slash) {
                *b = b.to_ascii_lowercase();
            }
        }
        if len <= 255 {
            let existing = zend_hash_str_find_ptr(
                executor_globals.zend_constants,
                buf.as_ptr() as *const ::core::ffi::c_char,
                len,
            ) as *mut zend_constant;
            if !existing.is_null() {
                return existing;
            }
        }
    }
    let mut lowercase_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
    let mut persistent: bool =
        crate::zend_type_core::const_is_persistent((*c).value.u2.constant_flags);
    let mut slash: *const ::core::ffi::c_char = strrchr(
        &raw mut (*(*c).name).val as *mut ::core::ffi::c_char,
        '\\' as i32,
    );
    if crate::zend_type_core::ptr_is_present(slash.is_null()) {
        lowercase_name = zend_string_init(
            &raw mut (*(*c).name).val as *mut ::core::ffi::c_char,
            (*(*c).name).len,
            persistent,
        ) as *mut zend_string;
        zend_str_tolower(
            &raw mut (*lowercase_name).val as *mut ::core::ffi::c_char,
            slash.offset_from(&raw mut (*(*c).name).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t,
        );
        lowercase_name = zend_new_interned_string.expect("non-null function pointer")(
            lowercase_name as *mut zend_string,
        ) as *mut zend_string;
        name = lowercase_name;
    } else {
        name = (*c).name;
    }
    (*c).filename = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::const_is_user((*c).value.u2.constant_flags) {
        let mut filename: *mut zend_string = zend_get_executed_filename_ex();
        if crate::zend_type_core::ptr_is_present(filename.is_null()) {
            (*c).filename = zend_string_copy(filename as *mut zend_string) as *mut zend_string;
        }
    }
    (*c).attributes = ::core::ptr::null_mut::<HashTable>();
    if crate::zend_type_core::const_register_pre_rejected(
        zend_string_equals_cstr(
            name,
            b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0,
        persistent,
        !zend_get_special_const(&raw mut (*name).val as *mut ::core::ffi::c_char, (*name).len)
            .is_null(),
    ) || {
        ret = zend_hash_add_constant(executor_globals.zend_constants, name, c)
            as *mut zend_constant;
        crate::zend_type_core::ptr_is_absent(ret.is_null())
    } {
        zend_error(
            E_WARNING,
            crate::zend_type_core::const_already_defined_format().as_ptr()
                as *const ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release((*c).name as *mut zend_string);
        if crate::zend_type_core::ptr_is_present((*c).filename.is_null()) {
            zend_string_release((*c).filename as *mut zend_string);
            (*c).filename = ::core::ptr::null_mut::<zend_string>();
        }
        if crate::zend_type_core::const_register_dtor_value(persistent) {
            zval_ptr_dtor_nogc(&raw mut (*c).value);
        }
    }
    if crate::zend_type_core::ptr_is_present(lowercase_name.is_null()) {
        zend_string_release(lowercase_name as *mut zend_string);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_constant_add_attributes(
    mut c: *mut zend_constant,
    mut attributes: *mut HashTable,
) {
    zend_gc_try_addref(&raw mut (*attributes).gc);
    (*c).attributes = attributes;
    let mut deprecated_attribute: *mut zend_attribute = zend_get_attribute_str(
        (*c).attributes,
        b"deprecated\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"deprecated\0" as *const u8 as *const ::core::ffi::c_char),
    );
    if crate::zend_type_core::ptr_is_present(deprecated_attribute.is_null()) {
        (*c).value.u2.constant_flags =
            crate::zend_type_core::const_set_deprecated((*c).value.u2.constant_flags);
    }
}
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_global_constant_attribute(
    mut c: *mut zend_constant,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t =
        crate::zend_type_core::const_attribute_flags((*c).value.u2.constant_flags);
    return zend_add_attribute(
        &raw mut (*c).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn register_zend_constants_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"E_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_PARSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_NOTICE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_CORE_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_CORE_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_COMPILE_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_COMPILE_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_USER_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_USER_WARNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_USER_NOTICE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut const_E_STRICT: *mut zend_constant = zend_register_long_constant(
        b"E_STRICT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_RECOVERABLE_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_DEPRECATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_USER_DEPRECATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"E_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long
            | (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_long) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"DEBUG_BACKTRACE_PROVIDE_OBJECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"DEBUG_BACKTRACE_IGNORE_ARGS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"ZEND_THREAD_SAFE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        false,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"ZEND_DEBUG_BUILD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        false,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"ZEND_VM_KIND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        zend_vm_kind_name[4 as ::core::ffi::c_int as usize],
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"TRUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        true,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"FALSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
        false,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_null_constant(
        b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_Deprecated_const_E_STRICT_0: *mut zend_attribute =
        zend_add_global_constant_attribute(
            const_E_STRICT,
            *zend_known_strings
                .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
                as *mut zend_string,
            2 as uint32_t,
        );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_E_STRICT_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_4 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_const_E_STRICT_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_const_E_STRICT_0_arg1_str: *mut zend_string = zend_string_init(
        b"the error level was removed\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"the error level was removed\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    )
        as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_E_STRICT_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_const_E_STRICT_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_const_E_STRICT_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
}
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
