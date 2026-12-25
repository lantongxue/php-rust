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
extern "C" {
    fn rand() -> ::core::ffi::c_int;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    fn _smart_string_alloc(str: *mut smart_string, len: size_t);
    fn redis_key_prefix(
        redis_sock: *const RedisSock,
        key: *mut *mut ::core::ffi::c_char,
        key_len: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn redis_key_prefix_zstr(
        redis_sock: *const RedisSock,
        key: *mut zend_string,
    ) -> *mut zend_string;
    fn redis_pack(
        redis_sock: *const RedisSock,
        z: *mut zval,
        val: *mut *mut ::core::ffi::c_char,
        val_len: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn cluster_hash_key(
        key: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ushort;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub a: size_t,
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
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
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
// Hand-written bitfield accessors (round 525, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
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
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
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
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisBackoff {
    pub algorithm: ::core::ffi::c_uint,
    pub base: zend_ulong,
    pub cap: zend_ulong,
    pub previous_backoff: zend_ulong,
}
pub type redis_sock_status = ::core::ffi::c_int;
pub const REDIS_SOCK_STATUS_READY: redis_sock_status = 3;
pub const REDIS_SOCK_STATUS_AUTHENTICATED: redis_sock_status = 2;
pub const REDIS_SOCK_STATUS_CONNECTED: redis_sock_status = 1;
pub const REDIS_SOCK_STATUS_DISCONNECTED: redis_sock_status = 0;
pub const REDIS_SOCK_STATUS_FAILED: redis_sock_status = -1;
pub type redis_serializer = ::core::ffi::c_uint;
pub const REDIS_SERIALIZER_PHPSER: redis_serializer = 5;
pub const REDIS_SERIALIZER_JSON: redis_serializer = 4;
pub const REDIS_SERIALIZER_MSGPACK: redis_serializer = 3;
pub const REDIS_SERIALIZER_IGBINARY: redis_serializer = 2;
pub const REDIS_SERIALIZER_PHP: redis_serializer = 1;
pub const REDIS_SERIALIZER_NONE: redis_serializer = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisHello {
    pub server: *mut zend_string,
    pub version: *mut zend_string,
}
pub type RedisSockType = ::core::ffi::c_uint;
pub const REDIS_SOCK_SESSION: RedisSockType = 4;
pub const REDIS_SOCK_SENTINEL: RedisSockType = 3;
pub const REDIS_SOCK_CLUSTER: RedisSockType = 2;
pub const REDIS_SOCK_ARRAY: RedisSockType = 1;
pub const REDIS_SOCK_STANDALONE: RedisSockType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisSock {
    pub type_0: RedisSockType,
    pub stream: *mut php_stream,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_int,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub context: *mut HashTable,
    pub timeout: ::core::ffi::c_double,
    pub read_timeout: ::core::ffi::c_double,
    pub retry_interval: ::core::ffi::c_long,
    pub max_retries: ::core::ffi::c_int,
    pub backoff: RedisBackoff,
    pub status: redis_sock_status,
    pub persistent: zend_bool,
    pub watching: zend_bool,
    pub persistent_id: *mut zend_string,
    pub subs: [*mut HashTable; 3],
    pub serializer: redis_serializer,
    pub pack_ignore_numbers: zend_bool,
    pub compression: ::core::ffi::c_int,
    pub compression_level: ::core::ffi::c_int,
    pub dbNumber: ::core::ffi::c_long,
    pub prefix: *mut zend_string,
    pub hello: RedisHello,
    pub mode: ::core::ffi::c_short,
    pub reply_callback: *mut fold_item,
    pub reply_callback_count: size_t,
    pub reply_callback_capacity: size_t,
    pub pipeline_cmd: smart_string,
    pub err: *mut zend_string,
    pub scan: ::core::ffi::c_int,
    pub readonly: zend_bool,
    pub reply_literal: zend_bool,
    pub null_mbulk_as_null: zend_bool,
    pub tcp_keepalive: zend_bool,
    pub txBytes: size_t,
    pub rxBytes: size_t,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fold_item {
    pub fun: FailableResultCallback,
    pub ctx: RedisCmdCtx,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisCmdCtx {
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub dtor: Option<RedisCmdCtxDtor>,
}
pub type RedisCmdCtxDtor = unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ptr: *mut ::core::ffi::c_void,
    pub mode: RedisCtxMode,
}
pub type RedisCtxMode = ::core::ffi::c_uint;
pub const REDIS_CTX_HELLO_VERSION: RedisCtxMode = 23;
pub const REDIS_CTX_HELLO_SERVER: RedisCtxMode = 22;
pub const REDIS_CTX_DECODE_JSON: RedisCtxMode = 21;
pub const REDIS_CTX_XAUTOCLAIM: RedisCtxMode = 20;
pub const REDIS_CTX_INCR: RedisCtxMode = 19;
pub const REDIS_CTX_WITHVALUES: RedisCtxMode = 18;
pub const REDIS_CTX_WITHSCORES: RedisCtxMode = 17;
pub const REDIS_CTX_COUNT: RedisCtxMode = 16;
pub const REDIS_CTX_FUNCTION: RedisCtxMode = 15;
pub const REDIS_CTX_COMMAND_INFO: RedisCtxMode = 14;
pub const REDIS_CTX_CLIENT_TRACKINGINFO: RedisCtxMode = 13;
pub const REDIS_CTX_CLIENT_LIST: RedisCtxMode = 12;
pub const REDIS_CTX_CLIENT_INFO: RedisCtxMode = 11;
pub const REDIS_CTX_ACL_LOG: RedisCtxMode = 10;
pub const REDIS_CTX_ACL_GETUSER: RedisCtxMode = 9;
pub const REDIS_CTX_VARIANT_STRINGS: RedisCtxMode = 8;
pub const REDIS_CTX_ZIPPED_INT: RedisCtxMode = 7;
pub const REDIS_CTX_ZIPPED_RAW: RedisCtxMode = 6;
pub const REDIS_CTX_MULTIBULK_RAW: RedisCtxMode = 5;
pub const REDIS_CTX_VARIANT: RedisCtxMode = 4;
pub const REDIS_CTX_LONG: RedisCtxMode = 3;
pub const REDIS_CTX_STRING: RedisCtxMode = 2;
pub const REDIS_CTX_BOOL: RedisCtxMode = 1;
pub const REDIS_CTX_DEFAULT: RedisCtxMode = 0;
pub type FailableResultCallback = Option<
    unsafe extern "C" fn(
        *mut zend_execute_data,
        *mut zval,
        *mut RedisSock,
        *mut zval,
        RedisCmdCtx,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisCmd {
    pub redis_sock: *mut RedisSock,
    pub slot: ::core::ffi::c_short,
    pub s: smart_string,
    pub ctx: RedisCmdCtx,
    pub argc: uint32_t,
    pub head: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RespHeader {
    pub str_0: *const ::core::ffi::c_char,
    pub len: size_t,
}
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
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
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 5845218878545276843;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 5845218878545276843;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        5845218878545276843 => {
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
    let mut result: size_t = smart_str_falloc(str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
    return result;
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
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
) {
    smart_str_append_unsigned_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    if php_zend_type_core::ptr_is_absent((*str).c.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (len >= (*str).a.wrapping_sub((*str).len)) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        if persistent {
            _smart_string_alloc_persistent(str, len);
        } else {
            _smart_string_alloc(str, len);
        }
    }
    return (*str).len.wrapping_add(len);
}
#[inline(always)]
unsafe extern "C" fn smart_string_free_ex(
    mut str: *mut smart_string,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*str).c as *mut ::core::ffi::c_void);
        } else {
            _efree((*str).c as *mut ::core::ffi::c_void);
        };
        (*str).c = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*str).len = 0 as size_t;
    (*str).a = (*str).len;
}
#[inline(always)]
unsafe extern "C" fn smart_string_0(mut str: *mut smart_string) {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        *(*str).c.offset((*str).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendc_ex(
    mut dest: *mut smart_string,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    (*dest).len = smart_string_alloc(dest, 1 as size_t, persistent);
    *(*dest).c.offset((*dest).len.wrapping_sub(1 as size_t) as isize) = ch;
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendl_ex(
    mut dest: *mut smart_string,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_string_alloc(dest, len, persistent);
    memcpy(
        (*dest).c.offset((*dest).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*dest).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_string_append_unsigned_ex(
    mut dest: *mut smart_string,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_string_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_string_reset(mut str: *mut smart_string) {
    (*str).len = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn redis_cmd_ctx_free(mut ctx: RedisCmdCtx) {
    if ctx.dtor.is_some() {
        ctx.dtor.expect("non-null function pointer")(ctx.c2rust_unnamed.ptr);
    }
}
pub const REDIS_MB_HDR: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"PHPREDISPHP\r\n\0")
};
pub const REDIS_MB_HDR_LEN: usize = (::core::mem::size_of::<[::core::ffi::c_char; 14]>()
    as usize)
    .wrapping_sub(1 as usize);
static mut bulk_header: [RespHeader; 33] = [RespHeader {
    str_0: ::core::ptr::null::<::core::ffi::c_char>(),
    len: 0,
}; 33];
#[inline(always)]
unsafe extern "C" fn bulk_header_get(mut n: size_t) -> *const RespHeader {
    return (&raw const bulk_header as *const RespHeader).offset(n as isize)
        as *const RespHeader;
}
#[inline]
unsafe extern "C" fn print_u64_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut n: uint64_t,
) -> *mut ::core::ffi::c_char {
    loop {
        buf = buf.offset(-1);
        *buf = (n.wrapping_rem(10 as uint64_t) as ::core::ffi::c_char
            as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
        n = n.wrapping_div(10 as uint64_t);
        if !(php_zend_type_core::value_is_positive(n)) {
            break;
        }
    }
    return buf;
}
#[inline]
unsafe extern "C" fn print_u32_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut n: uint32_t,
) -> *mut ::core::ffi::c_char {
    return print_u64_to_buf(buf, n as uint64_t);
}
unsafe extern "C" fn redis_cmd_alloc(mut redis_sock: *mut RedisSock) -> *mut RedisCmd {
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    cmd = _ecalloc(1 as size_t, ::core::mem::size_of::<RedisCmd>() as size_t)
        as *mut RedisCmd;
    (*cmd).redis_sock = redis_sock;
    (*cmd).slot = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    return cmd;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_create(
    mut redis_sock: *mut RedisSock,
    mut kw: *const ::core::ffi::c_char,
    mut kwlen: size_t,
) -> *mut RedisCmd {
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    cmd = redis_cmd_alloc(redis_sock);
    smart_string_appendl_ex(
        &raw mut (*cmd).s,
        b"PHPREDISPHP\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
    redis_cmd_cat_str(cmd, kw, kwlen);
    return cmd;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_reset(
    mut cmd: *mut RedisCmd,
    mut kw: *const ::core::ffi::c_char,
    mut kwlen: size_t,
) {
    redis_cmd_free_ctx(cmd);
    smart_string_reset(&raw mut (*cmd).s);
    (*cmd).argc = 0 as uint32_t;
    (*cmd).head = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*cmd).slot = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    smart_string_appendl_ex(
        &raw mut (*cmd).s,
        b"PHPREDISPHP\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
    redis_cmd_cat_str(cmd, kw, kwlen);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_free_ctx(mut cmd: *mut RedisCmd) {
    redis_cmd_ctx_free((*cmd).ctx);
    memset(
        &raw mut (*cmd).ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<RedisCmdCtx>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_free_ex(
    mut cmd: *mut RedisCmd,
    mut free_ctx: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_absent(cmd.is_null()) {
        return;
    }
    smart_string_free_ex(&raw mut (*cmd).s, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::value_is_nonzero(free_ctx) {
        redis_cmd_free_ctx(cmd);
    }
    _efree(cmd as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn redis_cmd_finalize(mut cmd: *mut RedisCmd) {
    let mut eptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present((*cmd).head.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*cmd).redis_sock.is_null())
        && (*(*cmd).redis_sock).type_0 as ::core::ffi::c_uint
            == REDIS_SOCK_CLUSTER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*cmd).slot as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
            || (*cmd).slot as ::core::ffi::c_int >= 16384 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error_noreturn(
                E_ERROR,
                b"Invalid Redis Cluster slot %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*cmd).slot as ::core::ffi::c_int,
            );
        }
    }
    eptr = (*cmd)
        .s
        .c
        .offset(REDIS_MB_HDR_LEN as isize)
        .offset(-(2 as ::core::ffi::c_int as isize));
    (*cmd).head = print_u32_to_buf(eptr, (*cmd).argc);
    (*cmd).head = (*cmd).head.offset(-1);
    *(*cmd).head = '*' as i32 as ::core::ffi::c_char;
    smart_string_0(&raw mut (*cmd).s);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_str(
    mut cmd: *mut RedisCmd,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    let mut hdr: *const RespHeader = ::core::ptr::null::<RespHeader>();
    if (*cmd).argc == UINT32_MAX as uint32_t {
        zend_error_noreturn(
            E_ERROR,
            b"Too many arguments\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (len
        < (::core::mem::size_of::<[RespHeader; 33]>() as usize)
            .wrapping_div(::core::mem::size_of::<RespHeader>() as usize))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        hdr = bulk_header_get(len);
        smart_string_appendl_ex(
            &raw mut (*cmd).s,
            (*hdr).str_0,
            (*hdr).len,
            0 as ::core::ffi::c_int != 0,
        );
    } else {
        smart_string_appendc_ex(
            &raw mut (*cmd).s,
            '$' as i32 as ::core::ffi::c_char,
            0 as ::core::ffi::c_int != 0,
        );
        smart_string_append_unsigned_ex(
            &raw mut (*cmd).s,
            len as zend_ulong,
            0 as ::core::ffi::c_int != 0,
        );
        smart_string_appendl_ex(
            &raw mut (*cmd).s,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        );
    }
    smart_string_appendl_ex(&raw mut (*cmd).s, str, len, 0 as ::core::ffi::c_int != 0);
    smart_string_appendl_ex(
        &raw mut (*cmd).s,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
    (*cmd).argc = (*cmd).argc.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_arrkey(
    mut cmd: *mut RedisCmd,
    mut str: *mut zend_string,
    mut idx: zend_ulong,
) {
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        redis_cmd_cat_zstr(cmd, str);
    } else {
        redis_cmd_cat_ulong(cmd, idx);
    };
}
#[inline]
unsafe extern "C" fn update_slot(
    mut cmd: *mut RedisCmd,
    mut key: *const ::core::ffi::c_char,
    mut keylen: size_t,
) -> zend_bool {
    let mut slot: ::core::ffi::c_short = 0;
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null())
        || (*(*cmd).redis_sock).type_0 as ::core::ffi::c_uint
            != REDIS_SOCK_CLUSTER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    slot = cluster_hash_key(key, keylen as ::core::ffi::c_int) as ::core::ffi::c_short;
    if (*cmd).slot as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
        (*cmd).slot = slot;
        return 1 as ::core::ffi::c_int != 0;
    }
    return if (*cmd).slot as ::core::ffi::c_int == slot as ::core::ffi::c_int {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_key_str(
    mut cmd: *mut RedisCmd,
    mut key: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    let mut aux: *mut ::core::ffi::c_char = key as *mut ::core::ffi::c_char;
    let mut keyfree: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        redis_cmd_cat_str(cmd, key, len);
        return 1 as ::core::ffi::c_int != 0;
    }
    keyfree = redis_key_prefix((*cmd).redis_sock, &raw mut aux, &raw mut len);
    if !update_slot(cmd, aux, len) {
        if php_zend_type_core::value_is_nonzero(keyfree) {
            _efree(aux as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    redis_cmd_cat_str(cmd, aux, len);
    if php_zend_type_core::value_is_nonzero(keyfree) {
        _efree(aux as *mut ::core::ffi::c_void);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_key_zval(
    mut cmd: *mut RedisCmd,
    mut zv: *mut zval,
) -> zend_bool {
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: ::core::ffi::c_int = 0;
    zstr = zval_get_tmp_string(zv as *mut zval, &raw mut tmp);
    ret = redis_cmd_cat_key_zstr(cmd, zstr) as ::core::ffi::c_int;
    zend_tmp_string_release(tmp);
    return php_zend_type_core::value_is_nonzero(ret);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_key_zstr(
    mut cmd: *mut RedisCmd,
    mut key: *mut zend_string,
) -> zend_bool {
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        redis_cmd_cat_zstr(cmd, key);
        return 1 as ::core::ffi::c_int != 0;
    }
    key = redis_key_prefix_zstr((*cmd).redis_sock, key);
    if !update_slot(cmd, &raw mut (*key).val as *mut ::core::ffi::c_char, (*key).len) {
        zend_string_release(key as *mut zend_string);
        return 0 as ::core::ffi::c_int != 0;
    }
    redis_cmd_cat_zstr(cmd, key);
    zend_string_release(key as *mut zend_string);
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_key_long(
    mut cmd: *mut RedisCmd,
    mut lval: zend_long,
) -> zend_bool {
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut keyfree: ::core::ffi::c_int = 0;
    let mut len: size_t = 0;
    key = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        lval,
    );
    len = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset_from(key) as ::core::ffi::c_long as size_t;
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        redis_cmd_cat_str(cmd, key, len);
        return 1 as ::core::ffi::c_int != 0;
    }
    keyfree = redis_key_prefix((*cmd).redis_sock, &raw mut key, &raw mut len);
    if !update_slot(cmd, key, len) {
        if php_zend_type_core::value_is_nonzero(keyfree) {
            _efree(key as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    redis_cmd_cat_str(cmd, key, len);
    if php_zend_type_core::value_is_nonzero(keyfree) {
        _efree(key as *mut ::core::ffi::c_void);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_key_arrkey(
    mut cmd: *mut RedisCmd,
    mut str: *mut zend_string,
    mut idx: zend_ulong,
) -> zend_bool {
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut keyfree: ::core::ffi::c_int = 0;
    let mut len: size_t = 0;
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        key = zend_print_ulong_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            idx,
        );
        len = (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(key) as ::core::ffi::c_long as size_t;
    } else {
        key = &raw mut (*str).val as *mut ::core::ffi::c_char;
        len = (*str).len;
    }
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        redis_cmd_cat_str(cmd, key, len);
        return 1 as ::core::ffi::c_int != 0;
    }
    keyfree = redis_key_prefix((*cmd).redis_sock, &raw mut key, &raw mut len);
    if !update_slot(cmd, key, len) {
        if php_zend_type_core::value_is_nonzero(keyfree) {
            _efree(key as *mut ::core::ffi::c_void);
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    redis_cmd_cat_str(cmd, key, len);
    if php_zend_type_core::value_is_nonzero(keyfree) {
        _efree(key as *mut ::core::ffi::c_void);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_zstr(
    mut cmd: *mut RedisCmd,
    mut str: *mut zend_string,
) {
    redis_cmd_cat_str(cmd, &raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_long(
    mut cmd: *mut RedisCmd,
    mut lval: zend_long,
) {
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    res = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        lval,
    );
    len = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset_from(res) as ::core::ffi::c_long as ::core::ffi::c_int;
    redis_cmd_cat_str(cmd, res, len as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_ulong(
    mut cmd: *mut RedisCmd,
    mut lval: zend_ulong,
) {
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    res = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        lval,
    );
    len = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset_from(res) as ::core::ffi::c_long as ::core::ffi::c_int;
    redis_cmd_cat_str(cmd, res, len as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_u64(mut cmd: *mut RedisCmd, mut u64: uint64_t) {
    let mut buf: [::core::ffi::c_char; 21] = [0; 21];
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    res = print_u64_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        u64,
    );
    len = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset_from(res) as ::core::ffi::c_long as ::core::ffi::c_int;
    redis_cmd_cat_str(cmd, res, len as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_double(
    mut cmd: *mut RedisCmd,
    mut dval: ::core::ffi::c_double,
) {
    let mut buf: [::core::ffi::c_char; 1077] = [0; 1077];
    let mut nul: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    zend_gcvt(
        dval,
        17 as ::core::ffi::c_int,
        '.' as i32 as ::core::ffi::c_char,
        'e' as i32 as ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    nul = memchr(
        &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 1077]>() as size_t,
    ) as *mut ::core::ffi::c_char;
    redis_cmd_cat_str(
        cmd,
        &raw mut buf as *mut ::core::ffi::c_char,
        nul.offset_from(&raw mut buf as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_zval_zstr(
    mut cmd: *mut RedisCmd,
    mut zv: *mut zval,
) {
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_FALSE => {
            redis_cmd_cat_str(
                cmd,
                b"0\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            return;
        }
        IS_TRUE => {
            redis_cmd_cat_str(
                cmd,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            return;
        }
        IS_LONG => {
            redis_cmd_cat_long(cmd, (*zv).value.lval);
            return;
        }
        IS_DOUBLE => {
            redis_cmd_cat_double(cmd, (*zv).value.dval);
            return;
        }
        _ => {
            zstr = zval_get_tmp_string(zv as *mut zval, &raw mut tmp);
            redis_cmd_cat_zstr(cmd, zstr);
            zend_tmp_string_release(tmp);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_cat_zval(mut cmd: *mut RedisCmd, mut zv: *mut zval) {
    let mut valfree: ::core::ffi::c_int = 0;
    let mut len: size_t = 0;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent((*cmd).redis_sock.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        redis_cmd_cat_zval_zstr(cmd, zv);
        return;
    }
    valfree = redis_pack((*cmd).redis_sock, zv, &raw mut str, &raw mut len);
    redis_cmd_cat_str(cmd, str, len);
    if php_zend_type_core::value_is_nonzero(valfree) {
        _efree(str as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn redis_cmd_vfmt(
    mut redis_sock: *mut RedisSock,
    mut kw: *const ::core::ffi::c_char,
    mut kw_len: size_t,
    mut fmt: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> *mut RedisCmd {
    let mut ret: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut len: size_t = 0;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ret = redis_cmd_create(redis_sock, kw, kw_len);
    while *fmt != 0 {
        match *fmt as ::core::ffi::c_int {
            115 => {
                str = ap.next_arg::<*mut ::core::ffi::c_char>();
                len = ap.next_arg::<size_t>();
                redis_cmd_cat_str(ret, str, len);
            }
            83 => {
                redis_cmd_cat_zstr(ret, ap.next_arg::<*mut zend_string>());
            }
            107 => {
                str = ap.next_arg::<*mut ::core::ffi::c_char>();
                len = ap.next_arg::<size_t>();
                redis_cmd_cat_key_str(ret, str, len);
            }
            75 => {
                redis_cmd_cat_key_zstr(ret, ap.next_arg::<*mut zend_string>());
            }
            118 => {
                redis_cmd_cat_zval(ret, ap.next_arg::<*mut zval>());
            }
            102 | 70 => {
                redis_cmd_cat_double(ret, ap.next_arg::<::core::ffi::c_double>());
            }
            105 | 100 => {
                redis_cmd_cat_long(ret, ap.next_arg::<::core::ffi::c_int>() as zend_long);
            }
            108 | 76 => {
                redis_cmd_cat_long(ret, ap.next_arg::<zend_long>());
            }
            _ => {}
        }
        fmt = fmt.offset(1);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_fmt(
    mut redis_sock: *mut RedisSock,
    mut kw: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut RedisCmd {
    redis_cmd_vfmt(redis_sock, kw, strlen(kw), fmt, args.clone())
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_fmt_ex(
    mut redis_sock: *mut RedisSock,
    mut kw: *const ::core::ffi::c_char,
    mut kw_len: size_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut RedisCmd {
    redis_cmd_vfmt(redis_sock, kw, kw_len, fmt, args.clone())
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_set_ctx_ex(
    mut cmd: *mut RedisCmd,
    mut ctx: *mut ::core::ffi::c_void,
    mut dtor: Option<RedisCmdCtxDtor>,
) {
    (*cmd).ctx.c2rust_unnamed.ptr = ctx;
    (*cmd).ctx.dtor = dtor;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_str(
    mut cmd: *mut RedisCmd,
) -> *const ::core::ffi::c_char {
    redis_cmd_finalize(cmd);
    return (*cmd).head;
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_len(mut cmd: *mut RedisCmd) -> size_t {
    redis_cmd_finalize(cmd);
    return (*cmd)
        .s
        .len
        .wrapping_sub(
            (*cmd).head.offset_from((*cmd).s.c) as ::core::ffi::c_long as size_t,
        );
}
#[no_mangle]
pub unsafe extern "C" fn redis_cmd_randslot(mut cmd: *mut RedisCmd) {
    if php_zend_type_core::ptr_is_present((*cmd).redis_sock.is_null())
        && (*(*cmd).redis_sock).type_0 as ::core::ffi::c_uint
            == REDIS_SOCK_CLUSTER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*cmd).slot = (rand() % REDIS_CLUSTER_MOD) as ::core::ffi::c_short;
    }
}
#[no_mangle]
pub unsafe extern "C" fn resp_str_cat_str(
    mut s: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: zend_ulong,
) {
    smart_str_appendc(s, '$' as i32 as ::core::ffi::c_char);
    smart_str_append_unsigned(s, len);
    smart_str_appendl_ex(
        s,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
    smart_str_appendl(s, str, len as size_t);
    smart_str_appendl_ex(
        s,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn resp_str_cat_cmd(
    mut s: *mut smart_str,
    mut argc: zend_ulong,
    mut kw: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    smart_str_appendc(s, '*' as i32 as ::core::ffi::c_char);
    smart_str_append_unsigned(s, (1 as zend_ulong).wrapping_add(argc));
    smart_str_appendl_ex(
        s,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    );
    resp_str_cat_str(s, kw, len as zend_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn resp_str_cat_zstr(
    mut s: *mut smart_str,
    mut str: *mut zend_string,
) {
    resp_str_cat_str(
        s,
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len as zend_ulong,
    );
}
pub const REDIS_CLUSTER_SLOTS: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
pub const REDIS_CLUSTER_MOD: ::core::ffi::c_int = REDIS_CLUSTER_SLOTS
    - 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    bulk_header = [
        RespHeader {
            str_0: b"$0\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$1\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$2\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$3\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$4\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$5\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$6\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$7\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$8\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$9\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$10\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$11\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$12\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$13\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$14\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$15\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$16\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$17\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$18\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$19\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$20\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$21\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$22\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$23\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$24\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$25\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$26\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$27\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$28\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$29\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$30\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$31\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        RespHeader {
            str_0: b"$32\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
