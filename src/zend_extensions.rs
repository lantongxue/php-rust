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
pub struct _IO_wide_data {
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
pub struct _zend_function_entry {
    _private: [u8; 0],
}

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
pub struct _zend_ini_parser_param {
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
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn dlopen(
        __file: *const ::core::ffi::c_char,
        __mode: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn dlclose(__handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn dlsym(
        __handle: *mut ::core::ffi::c_void,
        __name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn dlerror() -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_apply(l: *mut zend_llist, func: llist_apply_func_t);
    fn zend_llist_apply_with_del(
        l: *mut zend_llist,
        func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>,
    );
    fn zend_llist_apply_with_argument(
        l: *mut zend_llist,
        func: llist_apply_with_arg_func_t,
        arg: *mut ::core::ffi::c_void,
    );
    fn zend_llist_apply_with_arguments(
        l: *mut zend_llist,
        func: llist_apply_with_args_func_t,
        num_args: ::core::ffi::c_int,
        ...
    );
    fn zend_add_system_entropy(
        module_name: *const ::core::ffi::c_char,
        hook_name: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_void,
        size: size_t,
    ) -> zend_result;
    fn zend_append_version_info(extension: *const zend_extension);
    static mut compiler_globals: _zend_compiler_globals;
}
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
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type intptr_t = isize;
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
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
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
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type llist_apply_with_args_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_int, ::core::ffi::VaList) -> (),
>;
pub type llist_apply_with_arg_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
pub type llist_apply_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub struct _zend_extension_version_info {
    pub zend_extension_api_no: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_extension_version_info = _zend_extension_version_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension {
    pub name: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub author: *const ::core::ffi::c_char,
    pub URL: *const ::core::ffi::c_char,
    pub copyright: *const ::core::ffi::c_char,
    pub startup: startup_func_t,
    pub shutdown: shutdown_func_t,
    pub activate: activate_func_t,
    pub deactivate: deactivate_func_t,
    pub message_handler: message_handler_func_t,
    pub op_array_handler: op_array_handler_func_t,
    pub statement_handler: statement_handler_func_t,
    pub fcall_begin_handler: fcall_begin_handler_func_t,
    pub fcall_end_handler: fcall_end_handler_func_t,
    pub op_array_ctor: op_array_ctor_func_t,
    pub op_array_dtor: op_array_dtor_func_t,
    pub api_no_check: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub build_id_check:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t>;
pub type op_array_persist_calc_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> size_t>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type fcall_begin_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type statement_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type op_array_handler_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type message_handler_func_t =
    Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> ()>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type zend_extension = _zend_extension;
pub type startup_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int>;
pub type zend_extension_persist_data = _zend_extension_persist_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension_persist_data {
    pub op_array: *mut zend_op_array,
    pub size: size_t,
    pub mem: *mut ::core::ffi::c_char,
}
pub const RTLD_LAZY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const RTLD_GLOBAL: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_RTLD_MODE: ::core::ffi::c_int = RTLD_LAZY;
pub const ZEND_MAX_RESERVED_RESOURCES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[no_mangle]
pub static mut zend_extensions: zend_llist = _zend_llist {
    head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    count: 0,
    size: 0,
    dtor: None,
    persistent: 0,
    traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
};
#[no_mangle]
pub static mut zend_extension_flags: uint32_t = 0 as uint32_t;
#[no_mangle]
pub static mut zend_op_array_extension_handles: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut zend_internal_function_extension_handles: ::core::ffi::c_int =
    0 as ::core::ffi::c_int;
static mut last_resource_number: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn zend_load_extension(mut path: *const ::core::ffi::c_char) -> zend_result {
    let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    handle = dlopen(path, PHP_RTLD_MODE | RTLD_GLOBAL);
    if handle.is_null() {
        fprintf(
            stderr,
            b"Failed loading %s:  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            path,
            dlerror(),
        );
        return FAILURE;
    }
    return zend_load_extension_handle(handle, path);
}
#[no_mangle]
pub unsafe extern "C" fn zend_load_extension_handle(
    mut handle: *mut ::core::ffi::c_void,
    mut path: *const ::core::ffi::c_char,
) -> zend_result {
    let mut new_extension: *mut zend_extension = ::core::ptr::null_mut::<zend_extension>();
    let mut extension_version_info: *const zend_extension_version_info = dlsym(
        handle,
        b"extension_version_info\0" as *const u8 as *const ::core::ffi::c_char,
    )
        as *const zend_extension_version_info;
    if extension_version_info.is_null() {
        extension_version_info = dlsym(
            handle,
            b"_extension_version_info\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *const zend_extension_version_info;
    }
    new_extension = dlsym(
        handle,
        b"zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut zend_extension;
    if new_extension.is_null() {
        new_extension = dlsym(
            handle,
            b"_zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut zend_extension;
    }
    if extension_version_info.is_null() || new_extension.is_null() {
        fprintf(
            stderr,
            b"%s doesn't appear to be a valid Zend extension\n\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        dlclose(handle);
        return FAILURE;
    }
    if (*extension_version_info).zend_extension_api_no != ZEND_EXTENSION_API_NO
        && ((*new_extension).api_no_check.is_none()
            || (*new_extension)
                .api_no_check
                .expect("non-null function pointer")(ZEND_EXTENSION_API_NO)
                != SUCCESS as ::core::ffi::c_int)
    {
        if (*extension_version_info).zend_extension_api_no > ZEND_EXTENSION_API_NO {
            fprintf(
                stderr,
                b"%s requires Zend Engine API version %d.\nThe Zend Engine API version %d which is installed, is outdated.\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*new_extension).name,
                (*extension_version_info).zend_extension_api_no,
                ZEND_EXTENSION_API_NO,
            );
            dlclose(handle);
            return FAILURE;
        } else if (*extension_version_info).zend_extension_api_no < ZEND_EXTENSION_API_NO {
            fprintf(
                stderr,
                b"%s requires Zend Engine API version %d.\nThe Zend Engine API version %d which is installed, is newer.\nContact %s at %s for a later version of %s.\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*new_extension).name,
                (*extension_version_info).zend_extension_api_no,
                ZEND_EXTENSION_API_NO,
                (*new_extension).author,
                (*new_extension).URL,
                (*new_extension).name,
            );
            dlclose(handle);
            return FAILURE;
        }
    } else if strcmp(
        b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
        (*extension_version_info).build_id,
    ) != 0
        && ((*new_extension).build_id_check.is_none()
            || (*new_extension)
                .build_id_check
                .expect("non-null function pointer")(
                b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
            ) != SUCCESS as ::core::ffi::c_int)
    {
        fprintf(
            stderr,
            b"Cannot load %s - it was built with configuration %s, whereas running engine is %s\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*new_extension).name,
            (*extension_version_info).build_id,
            b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
        );
        dlclose(handle);
        return FAILURE;
    } else if !zend_get_extension((*new_extension).name).is_null() {
        fprintf(
            stderr,
            b"Cannot load %s - it was already loaded\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*new_extension).name,
        );
        dlclose(handle);
        return FAILURE;
    }
    zend_register_extension(new_extension, handle);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_extension(
    mut new_extension: *mut zend_extension,
    mut handle: *mut ::core::ffi::c_void,
) {
    let mut extension: zend_extension = _zend_extension {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        author: ::core::ptr::null::<::core::ffi::c_char>(),
        URL: ::core::ptr::null::<::core::ffi::c_char>(),
        copyright: ::core::ptr::null::<::core::ffi::c_char>(),
        startup: None,
        shutdown: None,
        activate: None,
        deactivate: None,
        message_handler: None,
        op_array_handler: None,
        statement_handler: None,
        fcall_begin_handler: None,
        fcall_end_handler: None,
        op_array_ctor: None,
        op_array_dtor: None,
        api_no_check: None,
        build_id_check: None,
        op_array_persist_calc: None,
        op_array_persist: None,
        reserved5: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved6: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved7: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        reserved8: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        handle: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        resource_number: 0,
    };
    extension = *new_extension;
    extension.handle = handle;
    zend_extension_dispatch_message(
        ZEND_EXTMSG_NEW_EXTENSION,
        &raw mut extension as *mut ::core::ffi::c_void,
    );
    zend_llist_add_element(
        &raw mut zend_extensions,
        &raw mut extension as *const ::core::ffi::c_void,
    );
    if extension.op_array_ctor.is_some() {
        zend_extension_flags |= ZEND_EXTENSIONS_HAVE_OP_ARRAY_CTOR as uint32_t;
    }
    if extension.op_array_dtor.is_some() {
        zend_extension_flags |= ZEND_EXTENSIONS_HAVE_OP_ARRAY_DTOR as uint32_t;
    }
    if extension.op_array_handler.is_some() {
        zend_extension_flags |= ZEND_EXTENSIONS_HAVE_OP_ARRAY_HANDLER as uint32_t;
    }
    if extension.op_array_persist_calc.is_some() {
        zend_extension_flags |= ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST_CALC as uint32_t;
    }
    if extension.op_array_persist.is_some() {
        zend_extension_flags |= ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST as uint32_t;
    }
}
unsafe extern "C" fn zend_extension_shutdown(mut extension: *mut zend_extension) {
    if (*extension).shutdown.is_some() {
        (*extension).shutdown.expect("non-null function pointer")(extension);
    }
}
unsafe extern "C" fn zend_extension_startup(
    mut extension: *mut zend_extension,
) -> ::core::ffi::c_int {
    if (*extension).startup.is_some() {
        if (*extension).startup.expect("non-null function pointer")(extension)
            != SUCCESS as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
        zend_append_version_info(extension);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_extensions_mechanism() {
    zend_llist_init(
        &raw mut zend_extensions,
        ::core::mem::size_of::<zend_extension>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
            llist_dtor_func_t,
        >(Some(
            zend_extension_dtor as unsafe extern "C" fn(*mut zend_extension) -> (),
        )),
        1 as ::core::ffi::c_uchar,
    );
    zend_op_array_extension_handles = 0 as ::core::ffi::c_int;
    zend_internal_function_extension_handles = 0 as ::core::ffi::c_int;
    last_resource_number = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_extensions() {
    zend_llist_apply_with_del(
        &raw mut zend_extensions,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>,
        >(Some(
            zend_extension_startup
                as unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int,
        )),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_shutdown_extensions() {
    zend_llist_apply(
        &raw mut zend_extensions,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
            llist_apply_func_t,
        >(Some(
            zend_extension_shutdown as unsafe extern "C" fn(*mut zend_extension) -> (),
        )),
    );
    zend_llist_destroy(&raw mut zend_extensions);
}
#[no_mangle]
pub unsafe extern "C" fn zend_extension_dtor(mut extension: *mut zend_extension) {
    if !(*extension).handle.is_null()
        && getenv(b"ZEND_DONT_UNLOAD_MODULES\0" as *const u8 as *const ::core::ffi::c_char)
            .is_null()
    {
        dlclose((*extension).handle);
    }
}
unsafe extern "C" fn zend_extension_message_dispatcher(
    mut extension: *const zend_extension,
    mut num_args: ::core::ffi::c_int,
    mut args: ::core::ffi::VaList,
) {
    let mut args = VaListImpl::from_va_list(args);
    let mut message: ::core::ffi::c_int = 0;
    let mut arg: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if (*extension).message_handler.is_none() || num_args != 2 as ::core::ffi::c_int {
        return;
    }
    message = args.arg::<::core::ffi::c_int>();
    arg = args.arg::<*mut ::core::ffi::c_void>();
    (*extension)
        .message_handler
        .expect("non-null function pointer")(message, arg);
}
#[no_mangle]
pub unsafe extern "C" fn zend_extension_dispatch_message(
    mut message: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    zend_llist_apply_with_arguments(
        &raw mut zend_extensions,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *const zend_extension,
                    ::core::ffi::c_int,
                    ::core::ffi::VaList,
                ) -> (),
            >,
            llist_apply_with_args_func_t,
        >(Some(
            zend_extension_message_dispatcher
                as unsafe extern "C" fn(
                    *const zend_extension,
                    ::core::ffi::c_int,
                    ::core::ffi::VaList,
                ) -> (),
        )),
        2 as ::core::ffi::c_int,
        message,
        arg,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_resource_handle(
    mut module_name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if last_resource_number < ZEND_MAX_RESERVED_RESOURCES {
        zend_add_system_entropy(
            module_name,
            b"zend_get_resource_handle\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut last_resource_number as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        );
        let fresh0 = last_resource_number;
        last_resource_number = last_resource_number + 1;
        return fresh0;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_op_array_extension_handle(
    mut module_name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let fresh1 = zend_op_array_extension_handles;
    zend_op_array_extension_handles = zend_op_array_extension_handles + 1;
    let mut handle: ::core::ffi::c_int = fresh1;
    zend_add_system_entropy(
        module_name,
        b"zend_get_op_array_extension_handle\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zend_op_array_extension_handles as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    return handle;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_op_array_extension_handles(
    mut module_name: *const ::core::ffi::c_char,
    mut handles: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut handle: ::core::ffi::c_int = zend_op_array_extension_handles;
    zend_op_array_extension_handles += handles;
    zend_add_system_entropy(
        module_name,
        b"zend_get_op_array_extension_handle\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zend_op_array_extension_handles as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    return handle;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_internal_function_extension_handle(
    mut module_name: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let fresh2 = zend_internal_function_extension_handles;
    zend_internal_function_extension_handles = zend_internal_function_extension_handles + 1;
    let mut handle: ::core::ffi::c_int = fresh2;
    zend_add_system_entropy(
        module_name,
        b"zend_get_internal_function_extension_handle\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zend_internal_function_extension_handles as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    return handle;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_internal_function_extension_handles(
    mut module_name: *const ::core::ffi::c_char,
    mut handles: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut handle: ::core::ffi::c_int = zend_internal_function_extension_handles;
    zend_internal_function_extension_handles += handles;
    zend_add_system_entropy(
        module_name,
        b"zend_get_internal_function_extension_handle\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zend_internal_function_extension_handles as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    return handle;
}
#[no_mangle]
pub unsafe extern "C" fn zend_internal_run_time_cache_reserved_size() -> size_t {
    return (zend_internal_function_extension_handles as size_t)
        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_init_internal_run_time_cache() {
    let mut rt_size: size_t = zend_internal_run_time_cache_reserved_size();
    if rt_size != 0 {
        let mut functions: size_t =
            zend_hash_num_elements(compiler_globals.function_table) as size_t;
        let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut __ht: *const HashTable = compiler_globals.class_table;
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
                ce = (*_z).value.ptr as *mut zend_class_entry;
                functions = functions
                    .wrapping_add(zend_hash_num_elements(&raw mut (*ce).function_table) as size_t);
            }
            _p = _p.offset(1);
        }
        let mut alloc_size: size_t = functions.wrapping_mul(rt_size);
        let mut ptr: *mut ::core::ffi::c_char = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(alloc_size)
        } else if 0 != 0 {
            if alloc_size <= 8 as size_t {
                _emalloc_8()
            } else if alloc_size <= 16 as size_t {
                _emalloc_16()
            } else if alloc_size <= 24 as size_t {
                _emalloc_24()
            } else if alloc_size <= 32 as size_t {
                _emalloc_32()
            } else if alloc_size <= 40 as size_t {
                _emalloc_40()
            } else if alloc_size <= 48 as size_t {
                _emalloc_48()
            } else if alloc_size <= 56 as size_t {
                _emalloc_56()
            } else if alloc_size <= 64 as size_t {
                _emalloc_64()
            } else if alloc_size <= 80 as size_t {
                _emalloc_80()
            } else if alloc_size <= 96 as size_t {
                _emalloc_96()
            } else if alloc_size <= 112 as size_t {
                _emalloc_112()
            } else if alloc_size <= 128 as size_t {
                _emalloc_128()
            } else if alloc_size <= 160 as size_t {
                _emalloc_160()
            } else if alloc_size <= 192 as size_t {
                _emalloc_192()
            } else if alloc_size <= 224 as size_t {
                _emalloc_224()
            } else if alloc_size <= 256 as size_t {
                _emalloc_256()
            } else if alloc_size <= 320 as size_t {
                _emalloc_320()
            } else if alloc_size <= 384 as size_t {
                _emalloc_384()
            } else if alloc_size <= 448 as size_t {
                _emalloc_448()
            } else if alloc_size <= 512 as size_t {
                _emalloc_512()
            } else if alloc_size <= 640 as size_t {
                _emalloc_640()
            } else if alloc_size <= 768 as size_t {
                _emalloc_768()
            } else if alloc_size <= 896 as size_t {
                _emalloc_896()
            } else if alloc_size <= 1024 as size_t {
                _emalloc_1024()
            } else if alloc_size <= 1280 as size_t {
                _emalloc_1280()
            } else if alloc_size <= 1536 as size_t {
                _emalloc_1536()
            } else if alloc_size <= 1792 as size_t {
                _emalloc_1792()
            } else if alloc_size <= 2048 as size_t {
                _emalloc_2048()
            } else if alloc_size <= 2560 as size_t {
                _emalloc_2560()
            } else if alloc_size <= 3072 as size_t {
                _emalloc_3072()
            } else if alloc_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(alloc_size)
            } else {
                _emalloc_huge(alloc_size)
            }
        } else {
            _emalloc(alloc_size)
        }) as *mut ::core::ffi::c_char;
        compiler_globals.internal_run_time_cache = ptr as *mut ::core::ffi::c_void;
        compiler_globals.internal_run_time_cache_size = alloc_size as uint32_t;
        let mut zif: *mut zend_internal_function =
            ::core::ptr::null_mut::<zend_internal_function>();
        let mut __ht_0: *const HashTable = compiler_globals.function_table;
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
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                zif = (*_z_0).value.ptr as *mut zend_internal_function;
                if !((*zif).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)
                    && (if (*zif).run_time_cache__ptr as uintptr_t
                        & 1 as ::core::ffi::c_long as uintptr_t
                        != 0
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset((*zif).run_time_cache__ptr as intptr_t as isize)
                            as *mut *mut ::core::ffi::c_void)
                    } else {
                        (*zif).run_time_cache__ptr as *mut ::core::ffi::c_void
                    })
                    .is_null()
                {
                    if (*zif).run_time_cache__ptr as uintptr_t
                        & 1 as ::core::ffi::c_long as uintptr_t
                        != 0
                    {
                        let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
                            as *mut ::core::ffi::c_char)
                            .offset((*zif).run_time_cache__ptr as intptr_t as isize)
                            as *mut *mut ::core::ffi::c_void;
                        *__p = ptr as *mut ::core::ffi::c_void;
                    } else {
                        (*zif).run_time_cache__ptr =
                            ptr as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void;
                    }
                    ptr = ptr.offset(rt_size as isize);
                }
            }
            _p_0 = _p_0.offset(1);
        }
        let mut __ht_1: *const HashTable = compiler_globals.class_table;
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
            if !((zval_get_type(_z_1) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                ce = (*_z_1).value.ptr as *mut zend_class_entry;
                let mut __ht_2: *const HashTable = &raw mut (*ce).function_table;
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
                    if !((zval_get_type(_z_2) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        zif = (*_z_2).value.ptr as *mut zend_internal_function;
                        if !((*zif).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)
                            && (if (*zif).run_time_cache__ptr as uintptr_t
                                & 1 as ::core::ffi::c_long as uintptr_t
                                != 0
                            {
                                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                                    .offset((*zif).run_time_cache__ptr as intptr_t as isize)
                                    as *mut *mut ::core::ffi::c_void)
                            } else {
                                (*zif).run_time_cache__ptr as *mut ::core::ffi::c_void
                            })
                            .is_null()
                        {
                            if (*zif).run_time_cache__ptr as uintptr_t
                                & 1 as ::core::ffi::c_long as uintptr_t
                                != 0
                            {
                                let mut __p_0: *mut *mut ::core::ffi::c_void =
                                    (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                                        .offset((*zif).run_time_cache__ptr as intptr_t as isize)
                                        as *mut *mut ::core::ffi::c_void;
                                *__p_0 = ptr as *mut ::core::ffi::c_void;
                            } else {
                                (*zif).run_time_cache__ptr = ptr as *mut ::core::ffi::c_void
                                    as *mut *mut ::core::ffi::c_void;
                            }
                            ptr = ptr.offset(rt_size as isize);
                        }
                    }
                    _p_2 = _p_2.offset(1);
                }
            }
            _p_1 = _p_1.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_reset_internal_run_time_cache() {
    if !compiler_globals.internal_run_time_cache.is_null() {
        memset(
            compiler_globals.internal_run_time_cache,
            0 as ::core::ffi::c_int,
            compiler_globals.internal_run_time_cache_size as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_extension(
    mut extension_name: *const ::core::ffi::c_char,
) -> *mut zend_extension {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    element = zend_extensions.head;
    while !element.is_null() {
        let mut extension: *mut zend_extension =
            &raw mut (*element).data as *mut ::core::ffi::c_char as *mut zend_extension;
        if strcmp((*extension).name, extension_name) == 0 {
            return extension;
        }
        element = (*element).next as *mut zend_llist_element;
    }
    return ::core::ptr::null_mut::<zend_extension>();
}
unsafe extern "C" fn zend_extension_op_array_persist_calc_handler(
    mut extension: *mut zend_extension,
    mut data: *mut zend_extension_persist_data,
) {
    if (*extension).op_array_persist_calc.is_some() {
        (*data).size = (*data).size.wrapping_add((*extension)
            .op_array_persist_calc
            .expect("non-null function pointer")(
            (*data).op_array
        ));
    }
}
unsafe extern "C" fn zend_extension_op_array_persist_handler(
    mut extension: *mut zend_extension,
    mut data: *mut zend_extension_persist_data,
) {
    if (*extension).op_array_persist.is_some() {
        let mut size: size_t = (*extension)
            .op_array_persist
            .expect("non-null function pointer")(
            (*data).op_array,
            (*data).mem as *mut ::core::ffi::c_void,
        );
        if size != 0 {
            (*data).mem = (*data).mem.offset(size as isize) as *mut ::core::ffi::c_void
                as *mut ::core::ffi::c_char;
            (*data).size = (*data).size.wrapping_add(size);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_extensions_op_array_persist_calc(
    mut op_array: *mut zend_op_array,
) -> size_t {
    if zend_extension_flags & ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST_CALC as uint32_t != 0 {
        let mut data: zend_extension_persist_data = _zend_extension_persist_data {
            op_array: ::core::ptr::null_mut::<zend_op_array>(),
            size: 0,
            mem: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        };
        data.op_array = op_array;
        data.size = 0 as size_t;
        data.mem = ::core::ptr::null_mut::<::core::ffi::c_char>();
        zend_llist_apply_with_argument(
            &raw mut zend_extensions,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zend_extension,
                        *mut zend_extension_persist_data,
                    ) -> (),
                >,
                llist_apply_with_arg_func_t,
            >(Some(
                zend_extension_op_array_persist_calc_handler
                    as unsafe extern "C" fn(
                        *mut zend_extension,
                        *mut zend_extension_persist_data,
                    ) -> (),
            )),
            &raw mut data as *mut ::core::ffi::c_void,
        );
        return data.size;
    }
    return 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_extensions_op_array_persist(
    mut op_array: *mut zend_op_array,
    mut mem: *mut ::core::ffi::c_void,
) -> size_t {
    if zend_extension_flags & ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST as uint32_t != 0 {
        let mut data: zend_extension_persist_data = _zend_extension_persist_data {
            op_array: ::core::ptr::null_mut::<zend_op_array>(),
            size: 0,
            mem: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        };
        data.op_array = op_array;
        data.size = 0 as size_t;
        data.mem = mem as *mut ::core::ffi::c_char;
        zend_llist_apply_with_argument(
            &raw mut zend_extensions,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zend_extension,
                        *mut zend_extension_persist_data,
                    ) -> (),
                >,
                llist_apply_with_arg_func_t,
            >(Some(
                zend_extension_op_array_persist_handler
                    as unsafe extern "C" fn(
                        *mut zend_extension,
                        *mut zend_extension_persist_data,
                    ) -> (),
            )),
            &raw mut data as *mut ::core::ffi::c_void,
        );
        return data.size;
    }
    return 0 as size_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_EXTENSION_API_NO: ::core::ffi::c_int = 420250925 as ::core::ffi::c_int;
pub const ZEND_EXTMSG_NEW_EXTENSION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_CTOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_DTOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_HANDLER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST_CALC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_PERSIST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes). Same hand-written struct as
// rounds 4 (zend_API) and 5 (zend_ast, zend_ptr_stack, zend_llist); see
// fixup-zend_API.py for the verification notes. x86_64 SysV-specific.
#[repr(C)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

impl VaListImpl {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        ::std::mem::transmute(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        ::std::mem::transmute_copy(self)
    }

    pub unsafe fn arg<T: 'static>(&mut self) -> T {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return ::std::ptr::read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return ::std::ptr::read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            ::std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        ::std::ptr::copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
    }
}
