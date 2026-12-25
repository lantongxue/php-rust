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
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn vsnprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    static mut zend_random_bytes_insecure: Option<
        unsafe extern "C" fn(
            *mut zend_random_bytes_insecure_state,
            *mut ::core::ffi::c_void,
            size_t,
        ) -> (),
    >;
    fn zend_error_zstr_at(
        type_0: ::core::ffi::c_int,
        filename: *mut zend_string,
        lineno: uint32_t,
        message: *mut zend_string,
    );
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_get_compiled_lineno() -> ::core::ffi::c_int;
    fn zend_is_compiling() -> bool;
    fn _exit(__status: ::core::ffi::c_int) -> !;
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_is_executing() -> bool;
    fn prctl(__option: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn zend_throw_unwind_exit();
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn madvise(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __advice: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mremap(
        __addr: *mut ::core::ffi::c_void,
        __old_len: size_t,
        __new_len: size_t,
        __flags: ::core::ffi::c_int,
        ...
    ) -> *mut ::core::ffi::c_void;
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
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct max_align_t {
    pub __clang_max_align_nonce1: ::core::ffi::c_longlong,
    pub __clang_max_align_nonce2: u128, // was ::f128::f128 (no f128 crate)
}
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_max_align_t = max_align_t;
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
pub type zend_mm_heap = _zend_mm_heap;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_heap {
    pub use_custom_heap: ::core::ffi::c_int,
    pub storage: *mut zend_mm_storage,
    pub size: size_t,
    pub peak: size_t,
    pub shadow_key: uintptr_t,
    pub free_slot: [*mut zend_mm_free_slot; 30],
    pub real_size: size_t,
    pub real_peak: size_t,
    pub limit: size_t,
    pub hard_limit: size_t,
    pub hard_limit_percent: zend_long,
    pub overflow: ::core::ffi::c_int,
    pub fallible: bool,
    pub huge_list: *mut zend_mm_huge_list,
    pub main_chunk: *mut zend_mm_chunk,
    pub cached_chunks: *mut zend_mm_chunk,
    pub chunks_count: ::core::ffi::c_int,
    pub peak_chunks_count: ::core::ffi::c_int,
    pub cached_chunks_count: ::core::ffi::c_int,
    pub avg_chunks_count: ::core::ffi::c_double,
    pub last_chunks_delete_boundary: ::core::ffi::c_int,
    pub last_chunks_delete_count: ::core::ffi::c_int,
    pub custom_heap: C2RustUnnamed_17,
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub max_allocs: uint64_t,
    pub rand_state: zend_random_bytes_insecure_state,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_random_bytes_insecure_state {
    pub align: zend_max_align_t,
    pub opaque: [uint64_t; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub tracked_allocs: *mut HashTable,
    pub debug: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub poison_alloc: bool,
    pub poison_alloc_value: uint8_t,
    pub poison_free: bool,
    pub poison_free_value: uint8_t,
    pub padding: uint8_t,
    pub check_freelists_on_shutdown: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub _gc: Option<unsafe extern "C" fn() -> size_t>,
    pub _shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()>,
}
pub type zend_mm_chunk = _zend_mm_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_chunk {
    pub heap: *mut zend_mm_heap,
    pub next: *mut zend_mm_chunk,
    pub prev: *mut zend_mm_chunk,
    pub free_pages: uint32_t,
    pub free_tail: uint32_t,
    pub num: uint32_t,
    pub reserve: [::core::ffi::c_char; 28],
    pub heap_slot: zend_mm_heap,
    pub free_map: zend_mm_page_map,
    pub map: [zend_mm_page_info; 512],
}
pub type zend_mm_page_info = uint32_t;
pub type zend_mm_page_map = [zend_mm_bitset; 8];
pub type zend_mm_bitset = zend_ulong;
pub type zend_mm_huge_list = _zend_mm_huge_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_huge_list {
    pub ptr: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub next: *mut zend_mm_huge_list,
}
pub type zend_mm_free_slot = _zend_mm_free_slot;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_free_slot {
    pub next_free_slot: *mut zend_mm_free_slot,
}
pub type zend_mm_storage = _zend_mm_storage;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_storage {
    pub handlers: zend_mm_handlers,
    pub data: *mut ::core::ffi::c_void,
}
pub type zend_mm_handlers = _zend_mm_handlers;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_handlers {
    pub chunk_alloc: zend_mm_chunk_alloc_t,
    pub chunk_free: zend_mm_chunk_free_t,
    pub chunk_truncate: zend_mm_chunk_truncate_t,
    pub chunk_extend: zend_mm_chunk_extend_t,
}
pub type zend_mm_chunk_extend_t = Option<
    unsafe extern "C" fn(
        *mut zend_mm_storage,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> bool,
>;
pub type zend_mm_chunk_truncate_t = Option<
    unsafe extern "C" fn(
        *mut zend_mm_storage,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> bool,
>;
pub type zend_mm_chunk_free_t = Option<
    unsafe extern "C" fn(*mut zend_mm_storage, *mut ::core::ffi::c_void, size_t) -> (),
>;
pub type zend_mm_chunk_alloc_t = Option<
    unsafe extern "C" fn(
        *mut zend_mm_storage,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type zend_alloc_globals = _zend_alloc_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_alloc_globals {
    pub mm_heap: *mut zend_mm_heap,
}
pub type zend_executor_globals = _zend_executor_globals;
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
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub type zend_mm_page = _zend_mm_page;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_page {
    pub bytes: [::core::ffi::c_char; 4096],
}
pub type zend_mm_bin = _zend_mm_bin;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mm_bin {
    pub bytes: [::core::ffi::c_char; 32768],
}
pub const _SC_PAGESIZE: C2RustUnnamed_18 = 30;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const _SC_SIGSTKSZ: C2RustUnnamed_18 = 250;
pub const _SC_MINSIGSTKSZ: C2RustUnnamed_18 = 249;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: C2RustUnnamed_18 = 248;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: C2RustUnnamed_18 = 247;
pub const _SC_XOPEN_STREAMS: C2RustUnnamed_18 = 246;
pub const _SC_TRACE_USER_EVENT_MAX: C2RustUnnamed_18 = 245;
pub const _SC_TRACE_SYS_MAX: C2RustUnnamed_18 = 244;
pub const _SC_TRACE_NAME_MAX: C2RustUnnamed_18 = 243;
pub const _SC_TRACE_EVENT_NAME_MAX: C2RustUnnamed_18 = 242;
pub const _SC_SS_REPL_MAX: C2RustUnnamed_18 = 241;
pub const _SC_V7_LPBIG_OFFBIG: C2RustUnnamed_18 = 240;
pub const _SC_V7_LP64_OFF64: C2RustUnnamed_18 = 239;
pub const _SC_V7_ILP32_OFFBIG: C2RustUnnamed_18 = 238;
pub const _SC_V7_ILP32_OFF32: C2RustUnnamed_18 = 237;
pub const _SC_RAW_SOCKETS: C2RustUnnamed_18 = 236;
pub const _SC_IPV6: C2RustUnnamed_18 = 235;
pub const _SC_LEVEL4_CACHE_LINESIZE: C2RustUnnamed_18 = 199;
pub const _SC_LEVEL4_CACHE_ASSOC: C2RustUnnamed_18 = 198;
pub const _SC_LEVEL4_CACHE_SIZE: C2RustUnnamed_18 = 197;
pub const _SC_LEVEL3_CACHE_LINESIZE: C2RustUnnamed_18 = 196;
pub const _SC_LEVEL3_CACHE_ASSOC: C2RustUnnamed_18 = 195;
pub const _SC_LEVEL3_CACHE_SIZE: C2RustUnnamed_18 = 194;
pub const _SC_LEVEL2_CACHE_LINESIZE: C2RustUnnamed_18 = 193;
pub const _SC_LEVEL2_CACHE_ASSOC: C2RustUnnamed_18 = 192;
pub const _SC_LEVEL2_CACHE_SIZE: C2RustUnnamed_18 = 191;
pub const _SC_LEVEL1_DCACHE_LINESIZE: C2RustUnnamed_18 = 190;
pub const _SC_LEVEL1_DCACHE_ASSOC: C2RustUnnamed_18 = 189;
pub const _SC_LEVEL1_DCACHE_SIZE: C2RustUnnamed_18 = 188;
pub const _SC_LEVEL1_ICACHE_LINESIZE: C2RustUnnamed_18 = 187;
pub const _SC_LEVEL1_ICACHE_ASSOC: C2RustUnnamed_18 = 186;
pub const _SC_LEVEL1_ICACHE_SIZE: C2RustUnnamed_18 = 185;
pub const _SC_TRACE_LOG: C2RustUnnamed_18 = 184;
pub const _SC_TRACE_INHERIT: C2RustUnnamed_18 = 183;
pub const _SC_TRACE_EVENT_FILTER: C2RustUnnamed_18 = 182;
pub const _SC_TRACE: C2RustUnnamed_18 = 181;
pub const _SC_HOST_NAME_MAX: C2RustUnnamed_18 = 180;
pub const _SC_V6_LPBIG_OFFBIG: C2RustUnnamed_18 = 179;
pub const _SC_V6_LP64_OFF64: C2RustUnnamed_18 = 178;
pub const _SC_V6_ILP32_OFFBIG: C2RustUnnamed_18 = 177;
pub const _SC_V6_ILP32_OFF32: C2RustUnnamed_18 = 176;
pub const _SC_2_PBS_CHECKPOINT: C2RustUnnamed_18 = 175;
pub const _SC_STREAMS: C2RustUnnamed_18 = 174;
pub const _SC_SYMLOOP_MAX: C2RustUnnamed_18 = 173;
pub const _SC_2_PBS_TRACK: C2RustUnnamed_18 = 172;
pub const _SC_2_PBS_MESSAGE: C2RustUnnamed_18 = 171;
pub const _SC_2_PBS_LOCATE: C2RustUnnamed_18 = 170;
pub const _SC_2_PBS_ACCOUNTING: C2RustUnnamed_18 = 169;
pub const _SC_2_PBS: C2RustUnnamed_18 = 168;
pub const _SC_USER_GROUPS_R: C2RustUnnamed_18 = 167;
pub const _SC_USER_GROUPS: C2RustUnnamed_18 = 166;
pub const _SC_TYPED_MEMORY_OBJECTS: C2RustUnnamed_18 = 165;
pub const _SC_TIMEOUTS: C2RustUnnamed_18 = 164;
pub const _SC_SYSTEM_DATABASE_R: C2RustUnnamed_18 = 163;
pub const _SC_SYSTEM_DATABASE: C2RustUnnamed_18 = 162;
pub const _SC_THREAD_SPORADIC_SERVER: C2RustUnnamed_18 = 161;
pub const _SC_SPORADIC_SERVER: C2RustUnnamed_18 = 160;
pub const _SC_SPAWN: C2RustUnnamed_18 = 159;
pub const _SC_SIGNALS: C2RustUnnamed_18 = 158;
pub const _SC_SHELL: C2RustUnnamed_18 = 157;
pub const _SC_REGEX_VERSION: C2RustUnnamed_18 = 156;
pub const _SC_REGEXP: C2RustUnnamed_18 = 155;
pub const _SC_SPIN_LOCKS: C2RustUnnamed_18 = 154;
pub const _SC_READER_WRITER_LOCKS: C2RustUnnamed_18 = 153;
pub const _SC_NETWORKING: C2RustUnnamed_18 = 152;
pub const _SC_SINGLE_PROCESS: C2RustUnnamed_18 = 151;
pub const _SC_MULTI_PROCESS: C2RustUnnamed_18 = 150;
pub const _SC_MONOTONIC_CLOCK: C2RustUnnamed_18 = 149;
pub const _SC_FILE_SYSTEM: C2RustUnnamed_18 = 148;
pub const _SC_FILE_LOCKING: C2RustUnnamed_18 = 147;
pub const _SC_FILE_ATTRIBUTES: C2RustUnnamed_18 = 146;
pub const _SC_PIPE: C2RustUnnamed_18 = 145;
pub const _SC_FIFO: C2RustUnnamed_18 = 144;
pub const _SC_FD_MGMT: C2RustUnnamed_18 = 143;
pub const _SC_DEVICE_SPECIFIC_R: C2RustUnnamed_18 = 142;
pub const _SC_DEVICE_SPECIFIC: C2RustUnnamed_18 = 141;
pub const _SC_DEVICE_IO: C2RustUnnamed_18 = 140;
pub const _SC_THREAD_CPUTIME: C2RustUnnamed_18 = 139;
pub const _SC_CPUTIME: C2RustUnnamed_18 = 138;
pub const _SC_CLOCK_SELECTION: C2RustUnnamed_18 = 137;
pub const _SC_C_LANG_SUPPORT_R: C2RustUnnamed_18 = 136;
pub const _SC_C_LANG_SUPPORT: C2RustUnnamed_18 = 135;
pub const _SC_BASE: C2RustUnnamed_18 = 134;
pub const _SC_BARRIERS: C2RustUnnamed_18 = 133;
pub const _SC_ADVISORY_INFO: C2RustUnnamed_18 = 132;
pub const _SC_XOPEN_REALTIME_THREADS: C2RustUnnamed_18 = 131;
pub const _SC_XOPEN_REALTIME: C2RustUnnamed_18 = 130;
pub const _SC_XOPEN_LEGACY: C2RustUnnamed_18 = 129;
pub const _SC_XBS5_LPBIG_OFFBIG: C2RustUnnamed_18 = 128;
pub const _SC_XBS5_LP64_OFF64: C2RustUnnamed_18 = 127;
pub const _SC_XBS5_ILP32_OFFBIG: C2RustUnnamed_18 = 126;
pub const _SC_XBS5_ILP32_OFF32: C2RustUnnamed_18 = 125;
pub const _SC_NL_TEXTMAX: C2RustUnnamed_18 = 124;
pub const _SC_NL_SETMAX: C2RustUnnamed_18 = 123;
pub const _SC_NL_NMAX: C2RustUnnamed_18 = 122;
pub const _SC_NL_MSGMAX: C2RustUnnamed_18 = 121;
pub const _SC_NL_LANGMAX: C2RustUnnamed_18 = 120;
pub const _SC_NL_ARGMAX: C2RustUnnamed_18 = 119;
pub const _SC_USHRT_MAX: C2RustUnnamed_18 = 118;
pub const _SC_ULONG_MAX: C2RustUnnamed_18 = 117;
pub const _SC_UINT_MAX: C2RustUnnamed_18 = 116;
pub const _SC_UCHAR_MAX: C2RustUnnamed_18 = 115;
pub const _SC_SHRT_MIN: C2RustUnnamed_18 = 114;
pub const _SC_SHRT_MAX: C2RustUnnamed_18 = 113;
pub const _SC_SCHAR_MIN: C2RustUnnamed_18 = 112;
pub const _SC_SCHAR_MAX: C2RustUnnamed_18 = 111;
pub const _SC_SSIZE_MAX: C2RustUnnamed_18 = 110;
pub const _SC_NZERO: C2RustUnnamed_18 = 109;
pub const _SC_MB_LEN_MAX: C2RustUnnamed_18 = 108;
pub const _SC_WORD_BIT: C2RustUnnamed_18 = 107;
pub const _SC_LONG_BIT: C2RustUnnamed_18 = 106;
pub const _SC_INT_MIN: C2RustUnnamed_18 = 105;
pub const _SC_INT_MAX: C2RustUnnamed_18 = 104;
pub const _SC_CHAR_MIN: C2RustUnnamed_18 = 103;
pub const _SC_CHAR_MAX: C2RustUnnamed_18 = 102;
pub const _SC_CHAR_BIT: C2RustUnnamed_18 = 101;
pub const _SC_XOPEN_XPG4: C2RustUnnamed_18 = 100;
pub const _SC_XOPEN_XPG3: C2RustUnnamed_18 = 99;
pub const _SC_XOPEN_XPG2: C2RustUnnamed_18 = 98;
pub const _SC_2_UPE: C2RustUnnamed_18 = 97;
pub const _SC_2_C_VERSION: C2RustUnnamed_18 = 96;
pub const _SC_2_CHAR_TERM: C2RustUnnamed_18 = 95;
pub const _SC_XOPEN_SHM: C2RustUnnamed_18 = 94;
pub const _SC_XOPEN_ENH_I18N: C2RustUnnamed_18 = 93;
pub const _SC_XOPEN_CRYPT: C2RustUnnamed_18 = 92;
pub const _SC_XOPEN_UNIX: C2RustUnnamed_18 = 91;
pub const _SC_XOPEN_XCU_VERSION: C2RustUnnamed_18 = 90;
pub const _SC_XOPEN_VERSION: C2RustUnnamed_18 = 89;
pub const _SC_PASS_MAX: C2RustUnnamed_18 = 88;
pub const _SC_ATEXIT_MAX: C2RustUnnamed_18 = 87;
pub const _SC_AVPHYS_PAGES: C2RustUnnamed_18 = 86;
pub const _SC_PHYS_PAGES: C2RustUnnamed_18 = 85;
pub const _SC_NPROCESSORS_ONLN: C2RustUnnamed_18 = 84;
pub const _SC_NPROCESSORS_CONF: C2RustUnnamed_18 = 83;
pub const _SC_THREAD_PROCESS_SHARED: C2RustUnnamed_18 = 82;
pub const _SC_THREAD_PRIO_PROTECT: C2RustUnnamed_18 = 81;
pub const _SC_THREAD_PRIO_INHERIT: C2RustUnnamed_18 = 80;
pub const _SC_THREAD_PRIORITY_SCHEDULING: C2RustUnnamed_18 = 79;
pub const _SC_THREAD_ATTR_STACKSIZE: C2RustUnnamed_18 = 78;
pub const _SC_THREAD_ATTR_STACKADDR: C2RustUnnamed_18 = 77;
pub const _SC_THREAD_THREADS_MAX: C2RustUnnamed_18 = 76;
pub const _SC_THREAD_STACK_MIN: C2RustUnnamed_18 = 75;
pub const _SC_THREAD_KEYS_MAX: C2RustUnnamed_18 = 74;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: C2RustUnnamed_18 = 73;
pub const _SC_TTY_NAME_MAX: C2RustUnnamed_18 = 72;
pub const _SC_LOGIN_NAME_MAX: C2RustUnnamed_18 = 71;
pub const _SC_GETPW_R_SIZE_MAX: C2RustUnnamed_18 = 70;
pub const _SC_GETGR_R_SIZE_MAX: C2RustUnnamed_18 = 69;
pub const _SC_THREAD_SAFE_FUNCTIONS: C2RustUnnamed_18 = 68;
pub const _SC_THREADS: C2RustUnnamed_18 = 67;
pub const _SC_T_IOV_MAX: C2RustUnnamed_18 = 66;
pub const _SC_PII_OSI_M: C2RustUnnamed_18 = 65;
pub const _SC_PII_OSI_CLTS: C2RustUnnamed_18 = 64;
pub const _SC_PII_OSI_COTS: C2RustUnnamed_18 = 63;
pub const _SC_PII_INTERNET_DGRAM: C2RustUnnamed_18 = 62;
pub const _SC_PII_INTERNET_STREAM: C2RustUnnamed_18 = 61;
pub const _SC_IOV_MAX: C2RustUnnamed_18 = 60;
pub const _SC_UIO_MAXIOV: C2RustUnnamed_18 = 60;
pub const _SC_SELECT: C2RustUnnamed_18 = 59;
pub const _SC_POLL: C2RustUnnamed_18 = 58;
pub const _SC_PII_OSI: C2RustUnnamed_18 = 57;
pub const _SC_PII_INTERNET: C2RustUnnamed_18 = 56;
pub const _SC_PII_SOCKET: C2RustUnnamed_18 = 55;
pub const _SC_PII_XTI: C2RustUnnamed_18 = 54;
pub const _SC_PII: C2RustUnnamed_18 = 53;
pub const _SC_2_LOCALEDEF: C2RustUnnamed_18 = 52;
pub const _SC_2_SW_DEV: C2RustUnnamed_18 = 51;
pub const _SC_2_FORT_RUN: C2RustUnnamed_18 = 50;
pub const _SC_2_FORT_DEV: C2RustUnnamed_18 = 49;
pub const _SC_2_C_DEV: C2RustUnnamed_18 = 48;
pub const _SC_2_C_BIND: C2RustUnnamed_18 = 47;
pub const _SC_2_VERSION: C2RustUnnamed_18 = 46;
pub const _SC_CHARCLASS_NAME_MAX: C2RustUnnamed_18 = 45;
pub const _SC_RE_DUP_MAX: C2RustUnnamed_18 = 44;
pub const _SC_LINE_MAX: C2RustUnnamed_18 = 43;
pub const _SC_EXPR_NEST_MAX: C2RustUnnamed_18 = 42;
pub const _SC_EQUIV_CLASS_MAX: C2RustUnnamed_18 = 41;
pub const _SC_COLL_WEIGHTS_MAX: C2RustUnnamed_18 = 40;
pub const _SC_BC_STRING_MAX: C2RustUnnamed_18 = 39;
pub const _SC_BC_SCALE_MAX: C2RustUnnamed_18 = 38;
pub const _SC_BC_DIM_MAX: C2RustUnnamed_18 = 37;
pub const _SC_BC_BASE_MAX: C2RustUnnamed_18 = 36;
pub const _SC_TIMER_MAX: C2RustUnnamed_18 = 35;
pub const _SC_SIGQUEUE_MAX: C2RustUnnamed_18 = 34;
pub const _SC_SEM_VALUE_MAX: C2RustUnnamed_18 = 33;
pub const _SC_SEM_NSEMS_MAX: C2RustUnnamed_18 = 32;
pub const _SC_RTSIG_MAX: C2RustUnnamed_18 = 31;
pub const _SC_VERSION: C2RustUnnamed_18 = 29;
pub const _SC_MQ_PRIO_MAX: C2RustUnnamed_18 = 28;
pub const _SC_MQ_OPEN_MAX: C2RustUnnamed_18 = 27;
pub const _SC_DELAYTIMER_MAX: C2RustUnnamed_18 = 26;
pub const _SC_AIO_PRIO_DELTA_MAX: C2RustUnnamed_18 = 25;
pub const _SC_AIO_MAX: C2RustUnnamed_18 = 24;
pub const _SC_AIO_LISTIO_MAX: C2RustUnnamed_18 = 23;
pub const _SC_SHARED_MEMORY_OBJECTS: C2RustUnnamed_18 = 22;
pub const _SC_SEMAPHORES: C2RustUnnamed_18 = 21;
pub const _SC_MESSAGE_PASSING: C2RustUnnamed_18 = 20;
pub const _SC_MEMORY_PROTECTION: C2RustUnnamed_18 = 19;
pub const _SC_MEMLOCK_RANGE: C2RustUnnamed_18 = 18;
pub const _SC_MEMLOCK: C2RustUnnamed_18 = 17;
pub const _SC_MAPPED_FILES: C2RustUnnamed_18 = 16;
pub const _SC_FSYNC: C2RustUnnamed_18 = 15;
pub const _SC_SYNCHRONIZED_IO: C2RustUnnamed_18 = 14;
pub const _SC_PRIORITIZED_IO: C2RustUnnamed_18 = 13;
pub const _SC_ASYNCHRONOUS_IO: C2RustUnnamed_18 = 12;
pub const _SC_TIMERS: C2RustUnnamed_18 = 11;
pub const _SC_PRIORITY_SCHEDULING: C2RustUnnamed_18 = 10;
pub const _SC_REALTIME_SIGNALS: C2RustUnnamed_18 = 9;
pub const _SC_SAVED_IDS: C2RustUnnamed_18 = 8;
pub const _SC_JOB_CONTROL: C2RustUnnamed_18 = 7;
pub const _SC_TZNAME_MAX: C2RustUnnamed_18 = 6;
pub const _SC_STREAM_MAX: C2RustUnnamed_18 = 5;
pub const _SC_OPEN_MAX: C2RustUnnamed_18 = 4;
pub const _SC_NGROUPS_MAX: C2RustUnnamed_18 = 3;
pub const _SC_CLK_TCK: C2RustUnnamed_18 = 2;
pub const _SC_CHILD_MAX: C2RustUnnamed_18 = 1;
pub const _SC_ARG_MAX: C2RustUnnamed_18 = 0;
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
#[inline]
unsafe extern "C" fn atoll(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_atomic_bool_store_ex(
    mut obj: *mut zend_atomic_bool,
    mut desired: bool,
) {
    // Stable equivalent of core::intrinsics::atomic_store_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)
        .store(desired, ::core::sync::atomic::Ordering::SeqCst);
}
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
static mut _real_page_size: size_t = ZEND_MM_PAGE_SIZE as size_t;
pub const ZEND_MM_FD: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZEND_MM_MIN_USEABLE_BIN_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZEND_MM_BITSET_LEN: usize = (::core::mem::size_of::<zend_mm_bitset>() as usize)
    .wrapping_mul(8 as usize);
pub const ZEND_MM_IS_LRUN: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const ZEND_MM_IS_SRUN: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const ZEND_MM_LRUN_PAGES_MASK: ::core::ffi::c_int = 0x3ff as ::core::ffi::c_int;
pub const ZEND_MM_LRUN_PAGES_OFFSET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_SRUN_BIN_NUM_MASK: ::core::ffi::c_int = 0x1f as ::core::ffi::c_int;
pub const ZEND_MM_SRUN_BIN_NUM_OFFSET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_SRUN_FREE_COUNTER_MASK: ::core::ffi::c_int = 0x1ff0000
    as ::core::ffi::c_int;
pub const ZEND_MM_SRUN_FREE_COUNTER_OFFSET: ::core::ffi::c_int = 16
    as ::core::ffi::c_int;
pub const ZEND_MM_NRUN_OFFSET_MASK: ::core::ffi::c_int = 0x1ff0000 as ::core::ffi::c_int;
pub const ZEND_MM_NRUN_OFFSET_OFFSET: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZEND_MM_BINS: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const ZEND_MM_LIMIT_MAX: size_t = -(1 as ::core::ffi::c_long) as size_t
    >> 1 as ::core::ffi::c_int;
static mut zend_mm_use_huge_pages: bool = false_0 != 0;
static mut zend_mm_max_allocs_reached: bool = false_0 != 0;
static mut bin_data_size: [uint32_t; 30] = [
    8 as ::core::ffi::c_int as uint32_t,
    16 as ::core::ffi::c_int as uint32_t,
    24 as ::core::ffi::c_int as uint32_t,
    32 as ::core::ffi::c_int as uint32_t,
    40 as ::core::ffi::c_int as uint32_t,
    48 as ::core::ffi::c_int as uint32_t,
    56 as ::core::ffi::c_int as uint32_t,
    64 as ::core::ffi::c_int as uint32_t,
    80 as ::core::ffi::c_int as uint32_t,
    96 as ::core::ffi::c_int as uint32_t,
    112 as ::core::ffi::c_int as uint32_t,
    128 as ::core::ffi::c_int as uint32_t,
    160 as ::core::ffi::c_int as uint32_t,
    192 as ::core::ffi::c_int as uint32_t,
    224 as ::core::ffi::c_int as uint32_t,
    256 as ::core::ffi::c_int as uint32_t,
    320 as ::core::ffi::c_int as uint32_t,
    384 as ::core::ffi::c_int as uint32_t,
    448 as ::core::ffi::c_int as uint32_t,
    512 as ::core::ffi::c_int as uint32_t,
    640 as ::core::ffi::c_int as uint32_t,
    768 as ::core::ffi::c_int as uint32_t,
    896 as ::core::ffi::c_int as uint32_t,
    1024 as ::core::ffi::c_int as uint32_t,
    1280 as ::core::ffi::c_int as uint32_t,
    1536 as ::core::ffi::c_int as uint32_t,
    1792 as ::core::ffi::c_int as uint32_t,
    2048 as ::core::ffi::c_int as uint32_t,
    2560 as ::core::ffi::c_int as uint32_t,
    3072 as ::core::ffi::c_int as uint32_t,
];
static mut bin_elements: [uint32_t; 30] = [
    512 as ::core::ffi::c_int as uint32_t,
    256 as ::core::ffi::c_int as uint32_t,
    170 as ::core::ffi::c_int as uint32_t,
    128 as ::core::ffi::c_int as uint32_t,
    102 as ::core::ffi::c_int as uint32_t,
    85 as ::core::ffi::c_int as uint32_t,
    73 as ::core::ffi::c_int as uint32_t,
    64 as ::core::ffi::c_int as uint32_t,
    51 as ::core::ffi::c_int as uint32_t,
    42 as ::core::ffi::c_int as uint32_t,
    36 as ::core::ffi::c_int as uint32_t,
    32 as ::core::ffi::c_int as uint32_t,
    25 as ::core::ffi::c_int as uint32_t,
    21 as ::core::ffi::c_int as uint32_t,
    18 as ::core::ffi::c_int as uint32_t,
    16 as ::core::ffi::c_int as uint32_t,
    64 as ::core::ffi::c_int as uint32_t,
    32 as ::core::ffi::c_int as uint32_t,
    9 as ::core::ffi::c_int as uint32_t,
    8 as ::core::ffi::c_int as uint32_t,
    32 as ::core::ffi::c_int as uint32_t,
    16 as ::core::ffi::c_int as uint32_t,
    9 as ::core::ffi::c_int as uint32_t,
    8 as ::core::ffi::c_int as uint32_t,
    16 as ::core::ffi::c_int as uint32_t,
    8 as ::core::ffi::c_int as uint32_t,
    16 as ::core::ffi::c_int as uint32_t,
    8 as ::core::ffi::c_int as uint32_t,
    8 as ::core::ffi::c_int as uint32_t,
    4 as ::core::ffi::c_int as uint32_t,
];
static mut bin_pages: [uint32_t; 30] = [
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    5 as ::core::ffi::c_int as uint32_t,
    3 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    1 as ::core::ffi::c_int as uint32_t,
    5 as ::core::ffi::c_int as uint32_t,
    3 as ::core::ffi::c_int as uint32_t,
    2 as ::core::ffi::c_int as uint32_t,
    2 as ::core::ffi::c_int as uint32_t,
    5 as ::core::ffi::c_int as uint32_t,
    3 as ::core::ffi::c_int as uint32_t,
    7 as ::core::ffi::c_int as uint32_t,
    4 as ::core::ffi::c_int as uint32_t,
    5 as ::core::ffi::c_int as uint32_t,
    3 as ::core::ffi::c_int as uint32_t,
];
unsafe extern "C" fn zend_mm_panic(mut message: *const ::core::ffi::c_char) -> ! {
    fprintf(stderr, b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, message);
    abort();
}
unsafe extern "C" fn zend_mm_delayed_verror(
    mut format: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut script_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut script_lineno: uint32_t = 0 as uint32_t;
    if zend_is_executing() {
        script_filename = zend_get_executed_filename_ex();
        script_lineno = zend_get_executed_lineno();
    } else if zend_is_compiling() {
        script_filename = zend_get_compiled_filename();
        script_lineno = zend_get_compiled_lineno() as uint32_t;
    }
    if crate::zend_type_core::ptr_is_absent(script_filename.is_null()) {
        script_filename = *zend_known_strings
            .offset(ZEND_STR_UNKNOWN_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string;
        script_lineno = 0 as uint32_t;
    }
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    vsnprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        format,
        args,
    );
    executor_globals.delayed_oom.message = zend_string_init(
        &raw mut buf as *mut ::core::ffi::c_char,
        strlen(&raw mut buf as *mut ::core::ffi::c_char),
        true_0 != 0,
    );
    zend_string_addref(script_filename as *mut zend_string);
    executor_globals.delayed_oom.filename = script_filename as *mut zend_string;
    executor_globals.delayed_oom.lineno = script_lineno;
    executor_globals.delayed_oom.state = ZEND_OOM_STATE_PENDING;
    zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
}
// The native variadic entry points produce a real VaList on each target.
unsafe extern "C" fn zend_mm_delayed_error(
    format: *const ::core::ffi::c_char,
    args: ...,
) {
    zend_mm_delayed_verror(format, args);
}

#[no_mangle]
pub unsafe extern "C" fn zend_mm_delayed_error_or_panic(
    delay: bool,
    format: *const ::core::ffi::c_char,
    args: ...,
) {
    if delay {
        zend_mm_delayed_verror(format, args);
    } else {
        let mut buf = [0; 1024];
        vsnprintf(buf.as_mut_ptr(), buf.len(), format, args);
        zend_mm_panic(buf.as_ptr());
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_oom_info_dtor(mut info: *mut zend_oom_info) {
    if crate::zend_type_core::ptr_is_present((*info).message.is_null()) {
        zend_string_release((*info).message);
        (*info).message = ::core::ptr::null_mut::<zend_string>();
    }
    if crate::zend_type_core::ptr_is_present((*info).filename.is_null()) {
        zend_string_release((*info).filename);
        (*info).filename = ::core::ptr::null_mut::<zend_string>();
    }
}
unsafe extern "C" fn zend_mm_hard_limit_error(
    mut heap: *mut zend_mm_heap,
    mut add_size: size_t,
) -> ! {
    let mut script_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut script_lineno: uint32_t = 0 as uint32_t;
    if zend_is_executing() {
        script_filename = zend_get_executed_filename_ex();
        script_lineno = zend_get_executed_lineno();
    } else if zend_is_compiling() {
        script_filename = zend_get_compiled_filename();
        script_lineno = zend_get_compiled_lineno() as uint32_t;
    }
    if crate::zend_type_core::ptr_is_absent(script_filename.is_null()) {
        script_filename = *zend_known_strings
            .offset(ZEND_STR_UNKNOWN_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string;
        script_lineno = 0 as uint32_t;
    }
    fprintf(
        stderr,
        b"Hard memory limit of %zu bytes exhausted (tried to allocate %zu bytes) in %s on line %d\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        (*heap).hard_limit,
        add_size,
        &raw mut (*script_filename).val as *mut ::core::ffi::c_char,
        script_lineno,
    );
    _exit(137 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_mm_check_limit(
    mut heap: *mut zend_mm_heap,
    mut add_size: size_t,
    mut gc: bool,
    mut did_gc: *mut bool,
) -> zend_result {
    if ((*heap).limit < (*heap).real_size
        || add_size > (*heap).limit.wrapping_sub((*heap).real_size))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::value_is_nonzero(gc as ::core::ffi::c_int) && zend_mm_gc(heap) != 0 {
            if crate::zend_type_core::ptr_is_present(did_gc.is_null()) {
                *did_gc = true_0 != 0;
            }
        }
        // Round 506: cached chunks are free memory but counted in
        // real_size — C frees them while over the soft limit before
        // the hard-limit check (Zend/zend_alloc.c zend_mm_check_limit;
        // gh24777). The translation predated that loop, so cached
        // chunks from earlier allocations/requests inflated real_size
        // and tripped the hard limit (gh11189, gh24777).
        while gc
            && crate::zend_type_core::ptr_is_present((*heap).cached_chunks.is_null())
            && ((*heap).limit < (*heap).real_size
                || add_size > (*heap).limit.wrapping_sub((*heap).real_size))
        {
            let p = (*heap).cached_chunks;
            (*heap).cached_chunks = (*p).next;
            zend_mm_chunk_free(heap, p as *mut ::core::ffi::c_void, ZEND_MM_CHUNK_SIZE);
            (*heap).cached_chunks_count -= 1;
            (*heap).real_size = (*heap).real_size.wrapping_sub(ZEND_MM_CHUNK_SIZE);
        }
        if !(*heap).fallible
            && add_size > (*heap).hard_limit.wrapping_sub((*heap).real_size)
        {
            zend_mm_hard_limit_error(heap, add_size);
        }
        if !gc
            || ((*heap).limit < (*heap).real_size
                || add_size > (*heap).limit.wrapping_sub((*heap).real_size))
        {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long == 0
            {
                // Round 19: explicit integer args (see zend_mm_delayed_error).
                let oom_args: [u64; 2] = [(*heap).limit as u64, add_size as u64];
                zend_mm_delayed_error(
                    b"Allowed memory size of %zu bytes exhausted (tried to allocate %zu bytes)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    oom_args[0] as size_t,
                    oom_args[1] as size_t,
                );
            }
            return (if crate::zend_type_core::value_is_nonzero((*heap).fallible as ::core::ffi::c_int) {
                FAILURE as ::core::ffi::c_int
            } else {
                SUCCESS as ::core::ffi::c_int
            }) as zend_result;
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn zend_mm_munmap(
    mut addr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    if munmap(addr, size) != 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"\nmunmap() failed: [%d] %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *__errno_location(),
            strerror(*__errno_location()),
        );
    }
}
unsafe extern "C" fn zend_mm_mmap(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if crate::zend_type_core::value_is_nonzero(zend_mm_use_huge_pages as ::core::ffi::c_int) && size == ZEND_MM_CHUNK_SIZE {
        let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        let mut mflags: ::core::ffi::c_int = MAP_PRIVATE | MAP_ANON;
        mflags |= MAP_HUGETLB;
        ptr = mmap(NULL_0, size, PROT_READ | PROT_WRITE, mflags, fd, 0 as __off_t);
        if ptr != MAP_FAILED {
            zend_mmap_set_name(
                ptr,
                size,
                b"zend_alloc\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ptr;
        }
    }
    ptr = mmap(
        NULL_0,
        size,
        PROT_READ | PROT_WRITE,
        MAP_PRIVATE | MAP_ANON,
        ZEND_MM_FD,
        0 as __off_t,
    );
    if ptr == MAP_FAILED {
        fprintf(
            stderr,
            b"\nmmap() failed: [%d] %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *__errno_location(),
            strerror(*__errno_location()),
        );
        return NULL_0;
    }
    zend_mmap_set_name(
        ptr,
        size,
        b"zend_alloc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_nts(
    mut bitset: zend_mm_bitset,
) -> ::core::ffi::c_int {
    return (!bitset).trailing_zeros() as i32;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_is_set(
    mut bitset: *mut zend_mm_bitset,
    mut bit: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return (*bitset
        .offset(
            (bit as usize)
                .wrapping_div(
                    (::core::mem::size_of::<zend_mm_bitset>() as usize)
                        .wrapping_mul(8 as usize),
                ) as isize,
        )
        >> (bit as usize
            & (::core::mem::size_of::<zend_mm_bitset>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize)) & 1 as zend_mm_bitset) as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_set_bit(
    mut bitset: *mut zend_mm_bitset,
    mut bit: ::core::ffi::c_int,
) {
    let ref mut fresh9 = *bitset
        .offset((bit as usize).wrapping_div(ZEND_MM_BITSET_LEN) as isize);
    *fresh9 = (*fresh9 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong)
            << (bit as usize & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)))
        as zend_mm_bitset;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_reset_bit(
    mut bitset: *mut zend_mm_bitset,
    mut bit: ::core::ffi::c_int,
) {
    let ref mut fresh2 = *bitset
        .offset((bit as usize).wrapping_div(ZEND_MM_BITSET_LEN) as isize);
    *fresh2 = (*fresh2 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong)
            << (bit as usize & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize))))
        as zend_mm_bitset;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_set_range(
    mut bitset: *mut zend_mm_bitset,
    mut start: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
) {
    if len == 1 as ::core::ffi::c_int {
        zend_mm_bitset_set_bit(bitset, start);
    } else {
        let mut pos: ::core::ffi::c_int = (start as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut end: ::core::ffi::c_int = ((start + len - 1 as ::core::ffi::c_int)
            as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut bit: ::core::ffi::c_int = (start as usize
            & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
        let mut tmp: zend_mm_bitset = 0;
        if pos != end {
            tmp = (-(1 as ::core::ffi::c_int) as zend_mm_bitset) << bit;
            let fresh7 = pos;
            pos = pos + 1;
            *bitset.offset(fresh7 as isize) |= tmp;
            while pos != end {
                let fresh8 = pos;
                pos = pos + 1;
                *bitset.offset(fresh8 as isize) = -(1 as ::core::ffi::c_int)
                    as zend_mm_bitset;
            }
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = -(1 as ::core::ffi::c_int) as zend_mm_bitset
                >> ZEND_MM_BITSET_LEN
                    .wrapping_sub(1 as usize)
                    .wrapping_sub(end as usize);
            *bitset.offset(pos as isize) |= tmp;
        } else {
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = (-(1 as ::core::ffi::c_int) as zend_mm_bitset) << bit;
            tmp
                &= -(1 as ::core::ffi::c_int) as zend_mm_bitset
                    >> ZEND_MM_BITSET_LEN
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(end as usize);
            *bitset.offset(pos as isize) |= tmp;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_reset_range(
    mut bitset: *mut zend_mm_bitset,
    mut start: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
) {
    if len == 1 as ::core::ffi::c_int {
        zend_mm_bitset_reset_bit(bitset, start);
    } else {
        let mut pos: ::core::ffi::c_int = (start as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut end: ::core::ffi::c_int = ((start + len - 1 as ::core::ffi::c_int)
            as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut bit: ::core::ffi::c_int = (start as usize
            & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
        let mut tmp: zend_mm_bitset = 0;
        if pos != end {
            tmp = !((1 as ::core::ffi::c_ulong) << bit)
                .wrapping_sub(1 as ::core::ffi::c_ulong) as zend_mm_bitset;
            let fresh0 = pos;
            pos = pos + 1;
            *bitset.offset(fresh0 as isize) &= !tmp;
            while pos != end {
                let fresh1 = pos;
                pos = pos + 1;
                *bitset.offset(fresh1 as isize) = 0 as zend_mm_bitset;
            }
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = -(1 as ::core::ffi::c_int) as zend_mm_bitset
                >> ZEND_MM_BITSET_LEN
                    .wrapping_sub(1 as usize)
                    .wrapping_sub(end as usize);
            *bitset.offset(pos as isize) &= !tmp;
        } else {
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = (-(1 as ::core::ffi::c_int) as zend_mm_bitset) << bit;
            tmp
                &= -(1 as ::core::ffi::c_int) as zend_mm_bitset
                    >> ZEND_MM_BITSET_LEN
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(end as usize);
            *bitset.offset(pos as isize) &= !tmp;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_bitset_is_free_range(
    mut bitset: *mut zend_mm_bitset,
    mut start: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if len == 1 as ::core::ffi::c_int {
        return (zend_mm_bitset_is_set(bitset, start) == 0) as ::core::ffi::c_int
    } else {
        let mut pos: ::core::ffi::c_int = (start as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut end: ::core::ffi::c_int = ((start + len - 1 as ::core::ffi::c_int)
            as usize)
            .wrapping_div(ZEND_MM_BITSET_LEN) as ::core::ffi::c_int;
        let mut bit: ::core::ffi::c_int = (start as usize
            & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
        let mut tmp: zend_mm_bitset = 0;
        if pos != end {
            tmp = (-(1 as ::core::ffi::c_int) as zend_mm_bitset) << bit;
            let fresh16 = pos;
            pos = pos + 1;
            if *bitset.offset(fresh16 as isize) & tmp != 0 as zend_mm_bitset {
                return 0 as ::core::ffi::c_int;
            }
            while pos != end {
                let fresh17 = pos;
                pos = pos + 1;
                if *bitset.offset(fresh17 as isize) != 0 as zend_mm_bitset {
                    return 0 as ::core::ffi::c_int;
                }
            }
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = -(1 as ::core::ffi::c_int) as zend_mm_bitset
                >> ZEND_MM_BITSET_LEN
                    .wrapping_sub(1 as usize)
                    .wrapping_sub(end as usize);
            return (*bitset.offset(pos as isize) & tmp == 0 as zend_mm_bitset)
                as ::core::ffi::c_int;
        } else {
            end = ((start + len - 1 as ::core::ffi::c_int) as usize
                & ZEND_MM_BITSET_LEN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
            tmp = (-(1 as ::core::ffi::c_int) as zend_mm_bitset) << bit;
            tmp
                &= -(1 as ::core::ffi::c_int) as zend_mm_bitset
                    >> ZEND_MM_BITSET_LEN
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(end as usize);
            return (*bitset.offset(pos as isize) & tmp == 0 as zend_mm_bitset)
                as ::core::ffi::c_int;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_hugepage(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    madvise(ptr, size, MADV_HUGEPAGE);
}
unsafe extern "C" fn zend_mm_chunk_alloc_int(
    mut size: size_t,
    mut alignment: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = zend_mm_mmap(size);
    if crate::zend_type_core::ptr_is_absent(ptr.is_null()) {
        return NULL_0
    } else if ptr as size_t & alignment.wrapping_sub(1 as size_t) == 0 as size_t {
        if zend_mm_use_huge_pages {
            zend_mm_hugepage(ptr, size);
        }
        return ptr;
    } else {
        let mut offset: size_t = 0;
        zend_mm_munmap(ptr, size);
        ptr = zend_mm_mmap(size.wrapping_add(alignment).wrapping_sub(_real_page_size));
        if crate::zend_type_core::ptr_is_absent(ptr.is_null()) {
            return NULL_0;
        }
        offset = ptr as size_t & alignment.wrapping_sub(1 as size_t);
        if crate::zend_type_core::value_is_nonzero(offset) {
            offset = alignment.wrapping_sub(offset);
            zend_mm_munmap(ptr, offset);
            ptr = (ptr as *mut ::core::ffi::c_char).offset(offset as isize)
                as *mut ::core::ffi::c_void;
            alignment = alignment.wrapping_sub(offset);
        }
        if alignment > _real_page_size {
            zend_mm_munmap(
                (ptr as *mut ::core::ffi::c_char).offset(size as isize)
                    as *mut ::core::ffi::c_void,
                alignment.wrapping_sub(_real_page_size),
            );
        }
        if zend_mm_use_huge_pages {
            zend_mm_hugepage(ptr, size);
        }
        return ptr;
    };
}
unsafe extern "C" fn zend_mm_chunk_alloc(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
    mut alignment: size_t,
) -> *mut ::core::ffi::c_void {
    if crate::zend_type_core::ptr_is_present((*heap).storage.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut ptr: *mut ::core::ffi::c_void = (*(*heap).storage)
            .handlers
            .chunk_alloc
            .expect("non-null function pointer")((*heap).storage, size, alignment);
        return ptr;
    }
    return zend_mm_chunk_alloc_int(size, alignment);
}
unsafe extern "C" fn zend_mm_chunk_free(
    mut heap: *mut zend_mm_heap,
    mut addr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    if crate::zend_type_core::ptr_is_present((*heap).storage.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*(*heap).storage)
            .handlers
            .chunk_free
            .expect("non-null function pointer")((*heap).storage, addr, size);
        return;
    }
    zend_mm_munmap(addr, size);
}
unsafe extern "C" fn zend_mm_chunk_truncate(
    mut heap: *mut zend_mm_heap,
    mut addr: *mut ::core::ffi::c_void,
    mut old_size: size_t,
    mut new_size: size_t,
) -> ::core::ffi::c_int {
    if crate::zend_type_core::ptr_is_present((*heap).storage.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*(*heap).storage).handlers.chunk_truncate.is_some() {
            return (*(*heap).storage)
                .handlers
                .chunk_truncate
                .expect(
                    "non-null function pointer",
                )((*heap).storage, addr, old_size, new_size) as ::core::ffi::c_int
        } else {
            return 0 as ::core::ffi::c_int
        }
    }
    zend_mm_munmap(
        (addr as *mut ::core::ffi::c_char).offset(new_size as isize)
            as *mut ::core::ffi::c_void,
        old_size.wrapping_sub(new_size),
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_mm_chunk_extend(
    mut heap: *mut zend_mm_heap,
    mut addr: *mut ::core::ffi::c_void,
    mut old_size: size_t,
    mut new_size: size_t,
) -> ::core::ffi::c_int {
    if crate::zend_type_core::ptr_is_present((*heap).storage.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*(*heap).storage).handlers.chunk_extend.is_some() {
            return (*(*heap).storage)
                .handlers
                .chunk_extend
                .expect(
                    "non-null function pointer",
                )((*heap).storage, addr, old_size, new_size) as ::core::ffi::c_int
        } else {
            return 0 as ::core::ffi::c_int
        }
    }
    let mut ptr: *mut ::core::ffi::c_void = mremap(
        addr,
        old_size,
        new_size,
        0 as ::core::ffi::c_int,
    );
    if ptr == MAP_FAILED {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_chunk_init(
    mut heap: *mut zend_mm_heap,
    mut chunk: *mut zend_mm_chunk,
) {
    (*chunk).heap = heap;
    (*chunk).next = (*heap).main_chunk;
    (*chunk).prev = (*(*heap).main_chunk).prev;
    (*(*chunk).prev).next = chunk;
    (*(*chunk).next).prev = chunk;
    (*chunk).free_pages = ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
        as uint32_t;
    (*chunk).free_tail = ZEND_MM_FIRST_PAGE as uint32_t;
    (*chunk).num = (*(*chunk).prev).num.wrapping_add(1 as uint32_t);
    (*chunk).free_map[0 as ::core::ffi::c_int as usize] = (((1 as ::core::ffi::c_long)
        << ZEND_MM_FIRST_PAGE) - 1 as ::core::ffi::c_long) as zend_mm_bitset;
    (*chunk).map[0 as ::core::ffi::c_int as usize] = (ZEND_MM_IS_LRUN
        | (1 as ::core::ffi::c_int) << ZEND_MM_LRUN_PAGES_OFFSET) as zend_mm_page_info;
}
unsafe extern "C" fn zend_mm_alloc_pages(
    mut heap: *mut zend_mm_heap,
    mut pages_count: uint32_t,
) -> *mut ::core::ffi::c_void {
    let mut chunk: *mut zend_mm_chunk = (*heap).main_chunk;
    let mut page_num: uint32_t = 0;
    let mut len: uint32_t = 0;
    let mut steps: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    's_10: loop {
        if !(((*chunk).free_pages < pages_count) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0)
        {
            let mut best: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            let mut best_len: uint32_t = ZEND_MM_PAGES as uint32_t;
            let mut free_tail: uint32_t = (*chunk).free_tail;
            let mut bitset: *mut zend_mm_bitset = &raw mut (*chunk).free_map
                as *mut zend_mm_bitset;
            let fresh4 = bitset;
            bitset = bitset.offset(1);
            let mut tmp: zend_mm_bitset = *fresh4;
            let mut i: uint32_t = 0 as uint32_t;
            's_34: loop {
                if tmp == -(1 as ::core::ffi::c_int) as zend_mm_bitset {
                    i = (i as ::core::ffi::c_ulong)
                        .wrapping_add(ZEND_MM_BITSET_LEN as ::core::ffi::c_ulong)
                        as uint32_t as uint32_t;
                    if i as size_t == ZEND_MM_PAGES {
                        if !(best > 0 as ::core::ffi::c_int) {
                            break;
                        }
                        page_num = best as uint32_t;
                        break 's_10;
                    } else {
                        let fresh5 = bitset;
                        bitset = bitset.offset(1);
                        tmp = *fresh5;
                    }
                } else {
                    page_num = i.wrapping_add(zend_mm_bitset_nts(tmp) as uint32_t);
                    tmp &= tmp.wrapping_add(1 as zend_mm_bitset);
                    while crate::zend_type_core::value_is_zero(tmp) {
                        i = (i as ::core::ffi::c_ulong)
                            .wrapping_add(ZEND_MM_BITSET_LEN as ::core::ffi::c_ulong)
                            as uint32_t as uint32_t;
                        if i >= free_tail || i as size_t == ZEND_MM_PAGES {
                            len = ZEND_MM_PAGES.wrapping_sub(page_num as size_t)
                                as uint32_t;
                            if len >= pages_count && len < best_len {
                                (*chunk).free_tail = page_num.wrapping_add(pages_count);
                                break 's_10;
                            } else {
                                (*chunk).free_tail = page_num;
                                if !(best > 0 as ::core::ffi::c_int) {
                                    break 's_34;
                                }
                                page_num = best as uint32_t;
                                break 's_10;
                            }
                        } else {
                            let fresh6 = bitset;
                            bitset = bitset.offset(1);
                            tmp = *fresh6;
                        }
                    }
                    len = i
                        .wrapping_add(zend_ulong_ntz(tmp as zend_ulong) as uint32_t)
                        .wrapping_sub(page_num);
                    if len >= pages_count {
                        if len == pages_count {
                            break 's_10;
                        }
                        if len < best_len {
                            best_len = len;
                            best = page_num as ::core::ffi::c_int;
                        }
                    }
                    tmp |= tmp.wrapping_sub(1 as zend_mm_bitset);
                }
            }
        }
        if (*chunk).next == (*heap).main_chunk {
            loop {
                if crate::zend_type_core::ptr_is_present((*heap).cached_chunks.is_null()) {
                    (*heap).cached_chunks_count -= 1;
                    chunk = (*heap).cached_chunks;
                    (*heap).cached_chunks = (*chunk).next;
                    break;
                } else {
                    let mut did_gc: bool = false_0 != 0;
                    if (zend_mm_check_limit(
                        heap,
                        (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            * 1024 as ::core::ffi::c_int) as size_t,
                        1 as ::core::ffi::c_int != 0,
                        &raw mut did_gc,
                    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        return NULL_0
                    } else {
                        if did_gc {
                            continue;
                        }
                        chunk = zend_mm_chunk_alloc(
                            heap,
                            ZEND_MM_CHUNK_SIZE,
                            ZEND_MM_CHUNK_SIZE,
                        ) as *mut zend_mm_chunk;
                        if crate::zend_type_core::ptr_is_absent(chunk.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            if zend_mm_gc(heap) != 0
                                && {
                                    chunk = zend_mm_chunk_alloc(
                                        heap,
                                        ZEND_MM_CHUNK_SIZE,
                                        ZEND_MM_CHUNK_SIZE,
                                    ) as *mut zend_mm_chunk;
                                    crate::zend_type_core::ptr_is_present(chunk.is_null())
                                }
                            {} else {
                                zend_out_of_memory();
                            }
                        }
                        let mut size: size_t = (*heap)
                            .real_size
                            .wrapping_add(ZEND_MM_CHUNK_SIZE);
                        let mut peak: size_t = if (*heap).real_peak > size {
                            (*heap).real_peak
                        } else {
                            size
                        };
                        (*heap).real_size = size;
                        (*heap).real_peak = peak;
                        break;
                    }
                }
            }
            (*heap).chunks_count += 1;
            if (*heap).chunks_count > (*heap).peak_chunks_count {
                (*heap).peak_chunks_count = (*heap).chunks_count;
            }
            zend_mm_chunk_init(heap, chunk);
            page_num = ZEND_MM_FIRST_PAGE as uint32_t;
            len = ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t) as uint32_t;
            break;
        } else {
            chunk = (*chunk).next;
            steps += 1;
        }
    }
    if steps > 2 as ::core::ffi::c_int && pages_count < 8 as uint32_t {
        if !((*(*chunk).next).prev == chunk) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if !((*(*chunk).prev).next == chunk) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*(*chunk).prev).next = (*chunk).next;
        (*(*chunk).next).prev = (*chunk).prev;
        (*chunk).next = (*(*heap).main_chunk).next;
        (*chunk).prev = (*heap).main_chunk;
        (*(*chunk).prev).next = chunk;
        (*(*chunk).next).prev = chunk;
    }
    (*chunk).free_pages = (*chunk).free_pages.wrapping_sub(pages_count);
    zend_mm_bitset_set_range(
        &raw mut (*chunk).free_map as *mut zend_mm_bitset,
        page_num as ::core::ffi::c_int,
        pages_count as ::core::ffi::c_int,
    );
    (*chunk).map[page_num as usize] = (ZEND_MM_IS_LRUN as uint32_t
        | pages_count << ZEND_MM_LRUN_PAGES_OFFSET) as zend_mm_page_info;
    if page_num == (*chunk).free_tail {
        (*chunk).free_tail = page_num.wrapping_add(pages_count);
    }
    return (chunk as *mut zend_mm_page).offset(page_num as isize)
        as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_alloc_large_ex(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut pages_count: ::core::ffi::c_int = size
        .wrapping_add(
            (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int) as size_t,
        )
        .wrapping_div((4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int;
    let mut ptr: *mut ::core::ffi::c_void = zend_mm_alloc_pages(
        heap,
        pages_count as uint32_t,
    );
    if crate::zend_type_core::ptr_is_absent(ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return NULL_0;
    }
    let mut size_0: size_t = (*heap)
        .size
        .wrapping_add((pages_count * ZEND_MM_PAGE_SIZE) as size_t);
    let mut peak: size_t = if (*heap).peak > size_0 { (*heap).peak } else { size_0 };
    (*heap).size = size_0;
    (*heap).peak = peak;
    return ptr;
}
#[inline(never)]
unsafe extern "C" fn zend_mm_alloc_large(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return zend_mm_alloc_large_ex(heap, size);
}
#[inline(always)]
unsafe extern "C" fn zend_mm_delete_chunk(
    mut heap: *mut zend_mm_heap,
    mut chunk: *mut zend_mm_chunk,
) {
    if !((*(*chunk).next).prev == chunk) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !((*(*chunk).prev).next == chunk) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*(*chunk).next).prev = (*chunk).prev;
    (*(*chunk).prev).next = (*chunk).next;
    (*heap).chunks_count -= 1;
    if (((*heap).chunks_count + (*heap).cached_chunks_count) as ::core::ffi::c_double)
        < (*heap).avg_chunks_count + 0.1f64
        || (*heap).chunks_count == (*heap).last_chunks_delete_boundary
            && (*heap).last_chunks_delete_count >= 4 as ::core::ffi::c_int
    {
        (*heap).cached_chunks_count += 1;
        (*chunk).next = (*heap).cached_chunks;
        (*heap).cached_chunks = chunk;
    } else {
        (*heap).real_size = (*heap).real_size.wrapping_sub(ZEND_MM_CHUNK_SIZE);
        if crate::zend_type_core::ptr_is_absent((*heap).cached_chunks.is_null()) {
            if (*heap).chunks_count != (*heap).last_chunks_delete_boundary {
                (*heap).last_chunks_delete_boundary = (*heap).chunks_count;
                (*heap).last_chunks_delete_count = 0 as ::core::ffi::c_int;
            } else {
                (*heap).last_chunks_delete_count += 1;
            }
        }
        if crate::zend_type_core::ptr_is_absent((*heap).cached_chunks.is_null()) || (*chunk).num > (*(*heap).cached_chunks).num
        {
            zend_mm_chunk_free(
                heap,
                chunk as *mut ::core::ffi::c_void,
                ZEND_MM_CHUNK_SIZE,
            );
        } else {
            (*chunk).next = (*(*heap).cached_chunks).next;
            zend_mm_chunk_free(
                heap,
                (*heap).cached_chunks as *mut ::core::ffi::c_void,
                ZEND_MM_CHUNK_SIZE,
            );
            (*heap).cached_chunks = chunk;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_free_pages_ex(
    mut heap: *mut zend_mm_heap,
    mut chunk: *mut zend_mm_chunk,
    mut page_num: uint32_t,
    mut pages_count: uint32_t,
    mut free_chunk: ::core::ffi::c_int,
) {
    (*chunk).free_pages = (*chunk).free_pages.wrapping_add(pages_count);
    zend_mm_bitset_reset_range(
        &raw mut (*chunk).free_map as *mut zend_mm_bitset,
        page_num as ::core::ffi::c_int,
        pages_count as ::core::ffi::c_int,
    );
    (*chunk).map[page_num as usize] = 0 as zend_mm_page_info;
    if (*chunk).free_tail == page_num.wrapping_add(pages_count) {
        (*chunk).free_tail = page_num;
    }
    if crate::zend_type_core::value_is_nonzero(free_chunk) && chunk != (*heap).main_chunk
        && (*chunk).free_pages as size_t
            == ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
    {
        zend_mm_delete_chunk(heap, chunk);
    }
}
#[inline(never)]
unsafe extern "C" fn zend_mm_free_pages(
    mut heap: *mut zend_mm_heap,
    mut chunk: *mut zend_mm_chunk,
    mut page_num: ::core::ffi::c_int,
    mut pages_count: ::core::ffi::c_int,
) {
    zend_mm_free_pages_ex(
        heap,
        chunk,
        page_num as uint32_t,
        pages_count as uint32_t,
        1 as ::core::ffi::c_int,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_mm_free_large(
    mut heap: *mut zend_mm_heap,
    mut chunk: *mut zend_mm_chunk,
    mut page_num: ::core::ffi::c_int,
    mut pages_count: ::core::ffi::c_int,
) {
    (*heap).size = (*heap)
        .size
        .wrapping_sub((pages_count * ZEND_MM_PAGE_SIZE) as size_t);
    zend_mm_free_pages(heap, chunk, page_num, pages_count);
}
#[inline(always)]
unsafe extern "C" fn zend_mm_small_size_to_bit(
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return ((size as ::core::ffi::c_uint).leading_zeros() as i32
        ^ 0x1f as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_small_size_to_bin(mut size: size_t) -> ::core::ffi::c_int {
    let mut t1: ::core::ffi::c_uint = 0;
    let mut t2: ::core::ffi::c_uint = 0;
    if size <= 64 as size_t {
        return (size.wrapping_sub((crate::zend_type_core::value_is_nonzero(size)) as ::core::ffi::c_int as size_t)
            >> 3 as ::core::ffi::c_int) as ::core::ffi::c_int
    } else {
        t1 = size.wrapping_sub(1 as size_t) as ::core::ffi::c_uint;
        t2 = (zend_mm_small_size_to_bit(t1 as ::core::ffi::c_int)
            - 3 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        t1 = t1 >> t2;
        t2 = t2.wrapping_sub(3 as ::core::ffi::c_uint);
        t2 = t2 << 2 as ::core::ffi::c_int;
        return t1.wrapping_add(t2) as ::core::ffi::c_int;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_encode_free_slot(
    mut heap: *const zend_mm_heap,
    mut slot: *const zend_mm_free_slot,
) -> *mut zend_mm_free_slot {
    return ((slot as uintptr_t).swap_bytes() ^ (*heap).shadow_key)
        as *mut zend_mm_free_slot;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_decode_free_slot_key(
    mut shadow_key: uintptr_t,
    mut slot: *mut zend_mm_free_slot,
) -> *mut zend_mm_free_slot {
    return (slot as uintptr_t ^ shadow_key).swap_bytes() as *mut zend_mm_free_slot;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_decode_free_slot(
    mut heap: *mut zend_mm_heap,
    mut slot: *mut zend_mm_free_slot,
) -> *mut zend_mm_free_slot {
    return zend_mm_decode_free_slot_key((*heap).shadow_key, slot);
}
#[inline(always)]
unsafe extern "C" fn zend_mm_set_next_free_slot(
    mut heap: *mut zend_mm_heap,
    mut bin_num: uint32_t,
    mut slot: *mut zend_mm_free_slot,
    mut next: *mut zend_mm_free_slot,
) {
    (*slot).next_free_slot = next;
    let ref mut fresh3 = *((slot as *mut ::core::ffi::c_char)
        .offset(bin_data_size[bin_num as usize] as isize)
        .offset(-(::core::mem::size_of::<*mut zend_mm_free_slot>() as usize as isize))
        as *mut *mut zend_mm_free_slot);
    *fresh3 = zend_mm_encode_free_slot(heap, next);
}
#[inline(always)]
unsafe extern "C" fn zend_mm_get_next_free_slot(
    mut heap: *mut zend_mm_heap,
    mut bin_num: uint32_t,
    mut slot: *mut zend_mm_free_slot,
) -> *mut zend_mm_free_slot {
    let mut next: *mut zend_mm_free_slot = (*slot).next_free_slot;
    if crate::zend_type_core::ptr_is_present(next.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut shadow: *mut zend_mm_free_slot = *((slot as *mut ::core::ffi::c_char)
            .offset(bin_data_size[bin_num as usize] as isize)
            .offset(
                -(::core::mem::size_of::<*mut zend_mm_free_slot>() as usize as isize),
            ) as *mut *mut zend_mm_free_slot);
        if (next != zend_mm_decode_free_slot(heap, shadow)) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return next;
}
#[inline(never)]
unsafe extern "C" fn zend_mm_alloc_small_slow(
    mut heap: *mut zend_mm_heap,
    mut bin_num: uint32_t,
) -> *mut ::core::ffi::c_void {
    let mut chunk: *mut zend_mm_chunk = ::core::ptr::null_mut::<zend_mm_chunk>();
    let mut page_num: ::core::ffi::c_int = 0;
    let mut bin: *mut zend_mm_bin = ::core::ptr::null_mut::<zend_mm_bin>();
    let mut p: *mut zend_mm_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    let mut end: *mut zend_mm_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    bin = zend_mm_alloc_pages(heap, bin_pages[bin_num as usize]) as *mut zend_mm_bin;
    if crate::zend_type_core::ptr_is_absent(bin.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*heap).size = (*heap)
            .size
            .wrapping_sub(bin_data_size[bin_num as usize] as size_t);
        return NULL_0;
    }
    chunk = (bin as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    page_num = (bin as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t))
        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
    (*chunk).map[page_num as usize] = (ZEND_MM_IS_SRUN as uint32_t
        | bin_num << ZEND_MM_SRUN_BIN_NUM_OFFSET) as zend_mm_page_info;
    if bin_pages[bin_num as usize] > 1 as uint32_t {
        let mut i: uint32_t = 1 as uint32_t;
        loop {
            (*chunk).map[(page_num as uint32_t).wrapping_add(i) as usize] = (ZEND_MM_IS_SRUN
                as uint32_t | ZEND_MM_IS_LRUN as uint32_t
                | bin_num << ZEND_MM_SRUN_BIN_NUM_OFFSET
                | i << ZEND_MM_NRUN_OFFSET_OFFSET) as zend_mm_page_info;
            i = i.wrapping_add(1);
            if !(i < bin_pages[bin_num as usize]) {
                break;
            }
        }
    }
    end = (bin as *mut ::core::ffi::c_char)
        .offset(
            bin_data_size[bin_num as usize]
                .wrapping_mul(bin_elements[bin_num as usize].wrapping_sub(1 as uint32_t))
                as isize,
        ) as *mut zend_mm_free_slot;
    p = (bin as *mut ::core::ffi::c_char)
        .offset(bin_data_size[bin_num as usize] as isize) as *mut zend_mm_free_slot;
    (*heap).free_slot[bin_num as usize] = p;
    loop {
        zend_mm_set_next_free_slot(
            heap,
            bin_num,
            p,
            (p as *mut ::core::ffi::c_char)
                .offset(bin_data_size[bin_num as usize] as isize)
                as *mut zend_mm_free_slot,
        );
        p = (p as *mut ::core::ffi::c_char)
            .offset(bin_data_size[bin_num as usize] as isize) as *mut zend_mm_free_slot;
        if !(p != end) {
            break;
        }
    }
    (*p).next_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    return bin as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_alloc_small(
    mut heap: *mut zend_mm_heap,
    mut bin_num: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut size: size_t = (*heap)
        .size
        .wrapping_add(bin_data_size[bin_num as usize] as size_t);
    let mut peak: size_t = if (*heap).peak > size { (*heap).peak } else { size };
    (*heap).size = size;
    (*heap).peak = peak;
    if !(*heap).free_slot[bin_num as usize].is_null() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let mut p: *mut zend_mm_free_slot = (*heap).free_slot[bin_num as usize];
        (*heap).free_slot[bin_num as usize] = zend_mm_get_next_free_slot(
            heap,
            bin_num as uint32_t,
            p,
        );
        return p as *mut ::core::ffi::c_void;
    } else {
        return zend_mm_alloc_small_slow(heap, bin_num as uint32_t)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_free_small(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut bin_num: ::core::ffi::c_int,
) {
    let mut p: *mut zend_mm_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    (*heap).size = (*heap).size.wrapping_sub(bin_data_size[bin_num as usize] as size_t);
    p = ptr as *mut zend_mm_free_slot;
    zend_mm_set_next_free_slot(
        heap,
        bin_num as uint32_t,
        p,
        (*heap).free_slot[bin_num as usize],
    );
    (*heap).free_slot[bin_num as usize] = p;
}
#[inline(always)]
unsafe extern "C" fn zend_mm_alloc_heap(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if size < ZEND_MM_MIN_USEABLE_BIN_SIZE as size_t {
        size = ZEND_MM_MIN_USEABLE_BIN_SIZE as size_t;
    }
    if (size <= 3072 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        ptr = zend_mm_alloc_small(heap, zend_mm_small_size_to_bin(size));
        return ptr;
    } else if (size
        <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(
                (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    * 1 as ::core::ffi::c_int) as size_t,
            )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ptr = zend_mm_alloc_large(heap, size);
        return ptr;
    } else {
        return zend_mm_alloc_huge(heap, size)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mm_free_heap(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut page_offset: size_t = ptr as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t);
    if (crate::zend_type_core::value_is_zero(page_offset)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_present(ptr.is_null()) {
            zend_mm_free_huge(heap, ptr);
        }
    } else {
        let mut chunk: *mut zend_mm_chunk = (ptr as size_t
            & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
        let mut page_num: ::core::ffi::c_int = page_offset
            .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
        let mut info: zend_mm_page_info = (*chunk).map[page_num as usize];
        if !((*chunk).heap == heap) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if (info & 0x80000000 as zend_mm_page_info != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_mm_free_small(
                heap,
                ptr,
                ((info & ZEND_MM_SRUN_BIN_NUM_MASK as zend_mm_page_info)
                    >> ZEND_MM_SRUN_BIN_NUM_OFFSET) as ::core::ffi::c_int,
            );
        } else {
            let mut pages_count: ::core::ffi::c_int = ((info
                & ZEND_MM_LRUN_PAGES_MASK as zend_mm_page_info)
                >> ZEND_MM_LRUN_PAGES_OFFSET) as ::core::ffi::c_int;
            if !(page_offset
                & (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int) as size_t == 0 as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_mm_panic(
                    b"zend_mm_heap corrupted\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            zend_mm_free_large(heap, chunk, page_num, pages_count);
        }
    };
}
unsafe extern "C" fn zend_mm_size(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) -> size_t {
    let mut page_offset: size_t = ptr as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t);
    if (crate::zend_type_core::value_is_zero(page_offset)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_mm_get_huge_block_size(heap, ptr)
    } else {
        let mut chunk: *mut zend_mm_chunk = ::core::ptr::null_mut::<zend_mm_chunk>();
        let mut page_num: ::core::ffi::c_int = 0;
        let mut info: zend_mm_page_info = 0;
        chunk = (ptr as size_t
            & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
        page_num = page_offset.wrapping_div(ZEND_MM_PAGE_SIZE as size_t)
            as ::core::ffi::c_int;
        info = (*chunk).map[page_num as usize];
        if !((*chunk).heap == heap) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if (info & 0x80000000 as zend_mm_page_info != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return bin_data_size[((info & ZEND_MM_SRUN_BIN_NUM_MASK as zend_mm_page_info)
                >> ZEND_MM_SRUN_BIN_NUM_OFFSET) as usize] as size_t
        } else {
            return ((info & ZEND_MM_LRUN_PAGES_MASK as zend_mm_page_info)
                >> ZEND_MM_LRUN_PAGES_OFFSET)
                .wrapping_mul(ZEND_MM_PAGE_SIZE as zend_mm_page_info) as size_t
        }
    };
}
#[inline(never)]
unsafe extern "C" fn zend_mm_realloc_slow(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut orig_peak: size_t = (*heap).peak;
    ret = zend_mm_alloc_heap(heap, size);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        memcpy(ret, ptr, copy_size);
        zend_mm_free_heap(heap, ptr);
    }
    if crate::zend_type_core::ptr_is_present(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*heap).peak = if orig_peak > (*heap).size { orig_peak } else { (*heap).size };
    }
    return ret;
}
#[inline(never)]
unsafe extern "C" fn zend_mm_realloc_huge(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut old_size: size_t = 0;
    let mut new_size: size_t = 0;
    old_size = zend_mm_get_huge_block_size(heap, ptr);
    if size > ZEND_MM_MAX_LARGE_SIZE {
        new_size = size.wrapping_add(_real_page_size.wrapping_sub(1 as size_t))
            & !_real_page_size.wrapping_sub(1 as size_t);
        if new_size == old_size {
            zend_mm_change_huge_block_size(heap, ptr, new_size);
            return ptr;
        } else if new_size < old_size {
            if zend_mm_chunk_truncate(heap, ptr, old_size, new_size) != 0 {
                (*heap).real_size = (*heap)
                    .real_size
                    .wrapping_sub(old_size.wrapping_sub(new_size));
                (*heap).size = (*heap)
                    .size
                    .wrapping_sub(old_size.wrapping_sub(new_size));
                zend_mm_change_huge_block_size(heap, ptr, new_size);
                return ptr;
            }
        } else {
            if (zend_mm_check_limit(
                heap,
                new_size.wrapping_sub(old_size),
                1 as ::core::ffi::c_int != 0,
                ::core::ptr::null_mut::<bool>(),
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return NULL_0;
            }
            if zend_mm_chunk_extend(heap, ptr, old_size, new_size) != 0 {
                (*heap).real_size = (*heap)
                    .real_size
                    .wrapping_add(new_size.wrapping_sub(old_size));
                (*heap).real_peak = if (*heap).real_peak > (*heap).real_size {
                    (*heap).real_peak
                } else {
                    (*heap).real_size
                };
                (*heap).size = (*heap)
                    .size
                    .wrapping_add(new_size.wrapping_sub(old_size));
                (*heap).peak = if (*heap).peak > (*heap).size {
                    (*heap).peak
                } else {
                    (*heap).size
                };
                zend_mm_change_huge_block_size(heap, ptr, new_size);
                return ptr;
            }
        }
    }
    return zend_mm_realloc_slow(
        heap,
        ptr,
        size,
        if old_size < copy_size { old_size } else { copy_size },
    );
}
#[inline(always)]
unsafe extern "C" fn zend_mm_realloc_heap(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut use_copy_size: bool,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut current_block: u64;
    let mut page_offset: size_t = 0;
    let mut old_size: size_t = 0;
    let mut new_size: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    page_offset = ptr as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t);
    if (crate::zend_type_core::value_is_zero(page_offset)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_absent(ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return _zend_mm_alloc(heap, size)
        } else {
            return zend_mm_realloc_huge(heap, ptr, size, copy_size)
        }
    } else {
        let mut chunk: *mut zend_mm_chunk = (ptr as size_t
            & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t)
                .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
        let mut page_num: ::core::ffi::c_int = page_offset
            .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
        let mut info: zend_mm_page_info = (*chunk).map[page_num as usize];
        if size < ZEND_MM_MIN_USEABLE_BIN_SIZE as size_t {
            size = ZEND_MM_MIN_USEABLE_BIN_SIZE as size_t;
        }
        if !((*chunk).heap == heap) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_mm_panic(
                b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set(info, ZEND_MM_IS_SRUN as zend_mm_page_info) {
            let mut old_bin_num: ::core::ffi::c_int = ((info
                & ZEND_MM_SRUN_BIN_NUM_MASK as zend_mm_page_info)
                >> ZEND_MM_SRUN_BIN_NUM_OFFSET) as ::core::ffi::c_int;
            old_size = bin_data_size[old_bin_num as usize] as size_t;
            if size <= old_size {
                if old_bin_num > 0 as ::core::ffi::c_int
                    && size
                        <= bin_data_size[(old_bin_num - 1 as ::core::ffi::c_int)
                            as usize] as size_t
                {
                    ret = zend_mm_alloc_small(heap, zend_mm_small_size_to_bin(size));
                    if crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        current_block = 159618882467703219;
                    } else {
                        copy_size = if crate::zend_type_core::value_is_nonzero(use_copy_size as ::core::ffi::c_int) {
                            if size < copy_size { size } else { copy_size }
                        } else {
                            size
                        };
                        memcpy(ret, ptr, copy_size);
                        zend_mm_free_small(heap, ptr, old_bin_num);
                        current_block = 14136749492126903395;
                    }
                } else {
                    ret = ptr;
                    current_block = 14136749492126903395;
                }
            } else if size <= ZEND_MM_MAX_SMALL_SIZE as size_t {
                let mut orig_peak: size_t = (*heap).peak;
                ret = zend_mm_alloc_small(heap, zend_mm_small_size_to_bin(size));
                if crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block = 159618882467703219;
                } else {
                    copy_size = if crate::zend_type_core::value_is_nonzero(use_copy_size as ::core::ffi::c_int) {
                        if old_size < copy_size { old_size } else { copy_size }
                    } else {
                        old_size
                    };
                    memcpy(ret, ptr, copy_size);
                    zend_mm_free_small(heap, ptr, old_bin_num);
                    (*heap).peak = if orig_peak > (*heap).size {
                        orig_peak
                    } else {
                        (*heap).size
                    };
                    current_block = 14136749492126903395;
                }
            } else {
                current_block = 9925100494328262799;
            }
            match current_block {
                9925100494328262799 => {}
                _ => {
                    match current_block {
                        159618882467703219 => return NULL_0,
                        _ => return ret,
                    }
                }
            }
        } else {
            if !(page_offset
                & (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int) as size_t == 0 as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_mm_panic(
                    b"zend_mm_heap corrupted\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            old_size = ((info & ZEND_MM_LRUN_PAGES_MASK as zend_mm_page_info)
                >> ZEND_MM_LRUN_PAGES_OFFSET)
                .wrapping_mul(ZEND_MM_PAGE_SIZE as zend_mm_page_info) as size_t;
            if size > ZEND_MM_MAX_SMALL_SIZE as size_t && size <= ZEND_MM_MAX_LARGE_SIZE
            {
                new_size = size
                    .wrapping_add(
                        (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int) as size_t,
                    )
                    & !(4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int) as size_t;
                if new_size == old_size {
                    return ptr
                } else if new_size < old_size {
                    let mut new_pages_count: ::core::ffi::c_int = new_size
                        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
                    let mut rest_pages_count: ::core::ffi::c_int = old_size
                        .wrapping_sub(new_size)
                        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
                    (*heap).size = (*heap)
                        .size
                        .wrapping_sub((rest_pages_count * ZEND_MM_PAGE_SIZE) as size_t);
                    (*chunk).map[page_num as usize] = (ZEND_MM_IS_LRUN
                        | new_pages_count << ZEND_MM_LRUN_PAGES_OFFSET)
                        as zend_mm_page_info;
                    (*chunk).free_pages = (*chunk)
                        .free_pages
                        .wrapping_add(rest_pages_count as uint32_t);
                    zend_mm_bitset_reset_range(
                        &raw mut (*chunk).free_map as *mut zend_mm_bitset,
                        page_num + new_pages_count,
                        rest_pages_count,
                    );
                    return ptr;
                } else {
                    let mut new_pages_count_0: ::core::ffi::c_int = new_size
                        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
                    let mut old_pages_count: ::core::ffi::c_int = old_size
                        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
                    if (page_num + new_pages_count_0) as size_t <= ZEND_MM_PAGES
                        && zend_mm_bitset_is_free_range(
                            &raw mut (*chunk).free_map as *mut zend_mm_bitset,
                            page_num + old_pages_count,
                            new_pages_count_0 - old_pages_count,
                        ) != 0
                    {
                        let mut size_0: size_t = (*heap)
                            .size
                            .wrapping_add(new_size.wrapping_sub(old_size));
                        let mut peak: size_t = if (*heap).peak > size_0 {
                            (*heap).peak
                        } else {
                            size_0
                        };
                        (*heap).size = size_0;
                        (*heap).peak = peak;
                        (*chunk).free_pages = (*chunk)
                            .free_pages
                            .wrapping_sub(
                                (new_pages_count_0 - old_pages_count) as uint32_t,
                            );
                        zend_mm_bitset_set_range(
                            &raw mut (*chunk).free_map as *mut zend_mm_bitset,
                            page_num + old_pages_count,
                            new_pages_count_0 - old_pages_count,
                        );
                        (*chunk).map[page_num as usize] = (ZEND_MM_IS_LRUN
                            | new_pages_count_0 << ZEND_MM_LRUN_PAGES_OFFSET)
                            as zend_mm_page_info;
                        return ptr;
                    }
                }
            }
        }
        copy_size = if old_size < copy_size { old_size } else { copy_size };
        return zend_mm_realloc_slow(heap, ptr, size, copy_size);
    };
}
unsafe extern "C" fn zend_mm_add_huge_block(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut was_fallible: bool = (*heap).fallible;
    (*heap).fallible = false_0 != 0;
    let mut list: *mut zend_mm_huge_list = zend_mm_alloc_heap(
        heap,
        ::core::mem::size_of::<zend_mm_huge_list>() as size_t,
    ) as *mut zend_mm_huge_list;
    (*list).ptr = ptr;
    (*list).size = size;
    (*list).next = (*heap).huge_list;
    (*heap).huge_list = list;
    (*heap).fallible = was_fallible;
}
unsafe extern "C" fn zend_mm_del_huge_block(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) -> size_t {
    let mut prev: *mut zend_mm_huge_list = ::core::ptr::null_mut::<zend_mm_huge_list>();
    let mut list: *mut zend_mm_huge_list = (*heap).huge_list;
    while crate::zend_type_core::ptr_is_present(list.is_null()) {
        if (*list).ptr == ptr {
            let mut size: size_t = 0;
            if crate::zend_type_core::ptr_is_present(prev.is_null()) {
                (*prev).next = (*list).next;
            } else {
                (*heap).huge_list = (*list).next;
            }
            size = (*list).size;
            zend_mm_free_heap(heap, list as *mut ::core::ffi::c_void);
            return size;
        }
        prev = list;
        list = (*list).next;
    }
    if (0 as ::core::ffi::c_int == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return 0 as size_t;
}
unsafe extern "C" fn zend_mm_get_huge_block_size(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) -> size_t {
    let mut list: *mut zend_mm_huge_list = (*heap).huge_list;
    while crate::zend_type_core::ptr_is_present(list.is_null()) {
        if (*list).ptr == ptr {
            return (*list).size;
        }
        list = (*list).next;
    }
    if (0 as ::core::ffi::c_int == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return 0 as size_t;
}
unsafe extern "C" fn zend_mm_change_huge_block_size(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut list: *mut zend_mm_huge_list = (*heap).huge_list;
    while crate::zend_type_core::ptr_is_present(list.is_null()) {
        if (*list).ptr == ptr {
            (*list).size = size;
            return;
        }
        list = (*list).next;
    }
}
unsafe extern "C" fn zend_mm_alloc_huge(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut alignment: size_t = _real_page_size;
    let mut new_size: size_t = size.wrapping_add(alignment.wrapping_sub(1 as size_t))
        & !alignment.wrapping_sub(1 as size_t);
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (new_size < size) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 2] = [size as u64, alignment as u64];
        zend_mm_delayed_error_or_panic(
            (*heap).fallible,
            b"Possible integer overflow in memory allocation (%zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
        );
        return NULL_0;
    }
    if (zend_mm_check_limit(
        heap,
        new_size,
        1 as ::core::ffi::c_int != 0,
        ::core::ptr::null_mut::<bool>(),
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return NULL_0;
    }
    ptr = zend_mm_chunk_alloc(heap, new_size, ZEND_MM_CHUNK_SIZE);
    if crate::zend_type_core::ptr_is_absent(ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if zend_mm_gc(heap) != 0
            && {
                ptr = zend_mm_chunk_alloc(heap, new_size, ZEND_MM_CHUNK_SIZE);
                crate::zend_type_core::ptr_is_present(ptr.is_null())
            }
        {} else {
            zend_out_of_memory();
        }
    }
    zend_mm_add_huge_block(heap, ptr, new_size);
    let mut size_0: size_t = (*heap).real_size.wrapping_add(new_size);
    let mut peak: size_t = if (*heap).real_peak > size_0 {
        (*heap).real_peak
    } else {
        size_0
    };
    (*heap).real_size = size_0;
    (*heap).real_peak = peak;
    let mut size_1: size_t = (*heap).size.wrapping_add(new_size);
    let mut peak_0: size_t = if (*heap).peak > size_1 { (*heap).peak } else { size_1 };
    (*heap).size = size_1;
    (*heap).peak = peak_0;
    return ptr;
}
unsafe extern "C" fn zend_mm_free_huge(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut size: size_t = 0;
    if !(ptr as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t) == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    size = zend_mm_del_huge_block(heap, ptr);
    zend_mm_chunk_free(heap, ptr, size);
    (*heap).real_size = (*heap).real_size.wrapping_sub(size);
    (*heap).size = (*heap).size.wrapping_sub(size);
}
unsafe extern "C" fn zend_mm_refresh_key(mut heap: *mut zend_mm_heap) {
    zend_random_bytes_insecure
        .expect(
            "non-null function pointer",
        )(
        &raw mut (*heap).rand_state,
        &raw mut (*heap).shadow_key as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<uintptr_t>() as size_t,
    );
}
unsafe extern "C" fn zend_mm_init_key(mut heap: *mut zend_mm_heap) {
    memset(
        &raw mut (*heap).rand_state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_random_bytes_insecure_state>() as size_t,
    );
    zend_mm_refresh_key(heap);
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_refresh_key_child(mut heap: *mut zend_mm_heap) {
    let mut old_key: uintptr_t = (*heap).shadow_key;
    zend_mm_init_key(heap);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < ZEND_MM_BINS {
        let mut slot: *mut zend_mm_free_slot = (*heap).free_slot[i as usize];
        if crate::zend_type_core::ptr_is_present(slot.is_null()) {
            let mut next: *mut zend_mm_free_slot = ::core::ptr::null_mut::<
                zend_mm_free_slot,
            >();
            loop {
                next = (*slot).next_free_slot;
                if crate::zend_type_core::ptr_is_absent(next.is_null()) {
                    break;
                }
                let mut shadow: *mut zend_mm_free_slot = *((slot
                    as *mut ::core::ffi::c_char)
                    .offset(bin_data_size[i as usize] as isize)
                    .offset(
                        -(::core::mem::size_of::<*mut zend_mm_free_slot>() as usize
                            as isize),
                    ) as *mut *mut zend_mm_free_slot);
                if (next != zend_mm_decode_free_slot_key(old_key, shadow))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_mm_panic(
                        b"zend_mm_heap corrupted\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                zend_mm_set_next_free_slot(heap, i as uint32_t, slot, next);
                slot = next;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn zend_mm_init() -> *mut zend_mm_heap {
    let mut chunk: *mut zend_mm_chunk = zend_mm_chunk_alloc_int(
        ZEND_MM_CHUNK_SIZE,
        ZEND_MM_CHUNK_SIZE,
    ) as *mut zend_mm_chunk;
    let mut heap: *mut zend_mm_heap = ::core::ptr::null_mut::<zend_mm_heap>();
    if crate::zend_type_core::ptr_is_absent(chunk.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        fprintf(
            stderr,
            b"Can't initialize heap\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_mm_heap>();
    }
    heap = &raw mut (*chunk).heap_slot;
    (*chunk).heap = heap;
    (*chunk).next = chunk;
    (*chunk).prev = chunk;
    (*chunk).free_pages = ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
        as uint32_t;
    (*chunk).free_tail = ZEND_MM_FIRST_PAGE as uint32_t;
    (*chunk).num = 0 as uint32_t;
    (*chunk).free_map[0 as ::core::ffi::c_int as usize] = (((1 as ::core::ffi::c_long)
        << ZEND_MM_FIRST_PAGE) - 1 as ::core::ffi::c_long) as zend_mm_bitset;
    (*chunk).map[0 as ::core::ffi::c_int as usize] = (ZEND_MM_IS_LRUN
        | (1 as ::core::ffi::c_int) << ZEND_MM_LRUN_PAGES_OFFSET) as zend_mm_page_info;
    (*heap).main_chunk = chunk;
    (*heap).cached_chunks = ::core::ptr::null_mut::<zend_mm_chunk>();
    (*heap).chunks_count = 1 as ::core::ffi::c_int;
    (*heap).peak_chunks_count = 1 as ::core::ffi::c_int;
    (*heap).cached_chunks_count = 0 as ::core::ffi::c_int;
    (*heap).avg_chunks_count = 1.0f64;
    (*heap).last_chunks_delete_boundary = 0 as ::core::ffi::c_int;
    (*heap).last_chunks_delete_count = 0 as ::core::ffi::c_int;
    (*heap).real_size = ZEND_MM_CHUNK_SIZE;
    (*heap).real_peak = ZEND_MM_CHUNK_SIZE;
    (*heap).size = 0 as size_t;
    (*heap).peak = 0 as size_t;
    zend_mm_init_key(heap);
    (*heap).limit = ZEND_MM_LIMIT_MAX;
    (*heap).hard_limit = ZEND_MM_LIMIT_MAX;
    (*heap).hard_limit_percent = -(1 as ::core::ffi::c_int) as zend_long;
    (*heap).overflow = 0 as ::core::ffi::c_int;
    (*heap).fallible = false_0 != 0;
    (*heap).use_custom_heap = ZEND_MM_CUSTOM_HEAP_NONE;
    (*heap).storage = ::core::ptr::null_mut::<zend_mm_storage>();
    (*heap).huge_list = ::core::ptr::null_mut::<zend_mm_huge_list>();
    return heap;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_gc(mut heap: *mut zend_mm_heap) -> size_t {
    let mut p: *mut zend_mm_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    let mut q: *mut zend_mm_free_slot = ::core::ptr::null_mut::<zend_mm_free_slot>();
    let mut chunk: *mut zend_mm_chunk = ::core::ptr::null_mut::<zend_mm_chunk>();
    let mut page_offset: size_t = 0;
    let mut page_num: ::core::ffi::c_int = 0;
    let mut info: zend_mm_page_info = 0;
    let mut i: uint32_t = 0;
    let mut free_counter: uint32_t = 0;
    let mut has_free_pages: bool = false;
    let mut collected: size_t = 0 as size_t;
    if crate::zend_type_core::value_is_nonzero((*heap).use_custom_heap) {
        let mut gc: Option<unsafe extern "C" fn() -> size_t> = (*heap).custom_heap._gc;
        if gc.is_some() {
            return gc.expect("non-null function pointer")();
        }
        return 0 as size_t;
    }
    i = 0 as uint32_t;
    while i < ZEND_MM_BINS as uint32_t {
        has_free_pages = false_0 != 0;
        p = (*heap).free_slot[i as usize];
        while crate::zend_type_core::ptr_is_present(p.is_null()) {
            chunk = (p as size_t
                & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    * 1024 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
            if !((*chunk).heap == heap) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_mm_panic(
                    b"zend_mm_heap corrupted\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            page_offset = p as size_t
                & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                    * 1024 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub(1 as size_t);
            page_num = page_offset.wrapping_div(ZEND_MM_PAGE_SIZE as size_t)
                as ::core::ffi::c_int;
            info = (*chunk).map[page_num as usize];
            if crate::zend_type_core::flags_any_set(info, ZEND_MM_IS_LRUN as zend_mm_page_info) {
                page_num = (page_num as zend_mm_page_info)
                    .wrapping_sub(
                        (info & ZEND_MM_NRUN_OFFSET_MASK as zend_mm_page_info)
                            >> ZEND_MM_NRUN_OFFSET_OFFSET,
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                info = (*chunk).map[page_num as usize];
            }
            free_counter = ((info & ZEND_MM_SRUN_FREE_COUNTER_MASK as zend_mm_page_info)
                >> ZEND_MM_SRUN_FREE_COUNTER_OFFSET)
                .wrapping_add(1 as zend_mm_page_info) as uint32_t;
            if free_counter == bin_elements[i as usize] {
                has_free_pages = true_0 != 0;
            }
            (*chunk).map[page_num as usize] = (ZEND_MM_IS_SRUN as uint32_t
                | i << ZEND_MM_SRUN_BIN_NUM_OFFSET
                | free_counter << ZEND_MM_SRUN_FREE_COUNTER_OFFSET) as zend_mm_page_info;
            p = zend_mm_get_next_free_slot(heap, i, p);
        }
        if has_free_pages {
            q = (&raw mut (*heap).free_slot as *mut *mut zend_mm_free_slot)
                .offset(i as isize) as *mut *mut zend_mm_free_slot
                as *mut zend_mm_free_slot;
            p = (*q).next_free_slot;
            while crate::zend_type_core::ptr_is_present(p.is_null()) {
                chunk = (p as size_t
                    & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
                if !((*chunk).heap == heap) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_mm_panic(
                        b"zend_mm_heap corrupted\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                page_offset = p as size_t
                    & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(1 as size_t);
                page_num = page_offset.wrapping_div(ZEND_MM_PAGE_SIZE as size_t)
                    as ::core::ffi::c_int;
                info = (*chunk).map[page_num as usize];
                if crate::zend_type_core::flags_any_set(info, ZEND_MM_IS_LRUN as zend_mm_page_info) {
                    page_num = (page_num as zend_mm_page_info)
                        .wrapping_sub(
                            (info & ZEND_MM_NRUN_OFFSET_MASK as zend_mm_page_info)
                                >> ZEND_MM_NRUN_OFFSET_OFFSET,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    info = (*chunk).map[page_num as usize];
                }
                if (info & ZEND_MM_SRUN_FREE_COUNTER_MASK as zend_mm_page_info)
                    >> ZEND_MM_SRUN_FREE_COUNTER_OFFSET == bin_elements[i as usize]
                {
                    p = zend_mm_get_next_free_slot(heap, i, p);
                    if q
                        == (&raw mut (*heap).free_slot as *mut *mut zend_mm_free_slot)
                            .offset(i as isize) as *mut *mut zend_mm_free_slot
                            as *mut zend_mm_free_slot
                    {
                        (*q).next_free_slot = p;
                    } else {
                        zend_mm_set_next_free_slot(heap, i, q, p);
                    }
                } else {
                    q = p;
                    if q
                        == (&raw mut (*heap).free_slot as *mut *mut zend_mm_free_slot)
                            .offset(i as isize) as *mut *mut zend_mm_free_slot
                            as *mut zend_mm_free_slot
                    {
                        p = (*q).next_free_slot;
                    } else {
                        p = zend_mm_get_next_free_slot(heap, i, q);
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    chunk = (*heap).main_chunk;
    loop {
        i = ZEND_MM_FIRST_PAGE as uint32_t;
        while i < (*chunk).free_tail {
            if zend_mm_bitset_is_set(
                &raw mut (*chunk).free_map as *mut zend_mm_bitset,
                i as ::core::ffi::c_int,
            ) != 0
            {
                info = (*chunk).map[i as usize];
                if crate::zend_type_core::flags_any_set(info, ZEND_MM_IS_SRUN as zend_mm_page_info) {
                    let mut bin_num: ::core::ffi::c_int = ((info
                        & ZEND_MM_SRUN_BIN_NUM_MASK as zend_mm_page_info)
                        >> ZEND_MM_SRUN_BIN_NUM_OFFSET) as ::core::ffi::c_int;
                    let mut pages_count: ::core::ffi::c_int = bin_pages[bin_num as usize]
                        as ::core::ffi::c_int;
                    if (info & ZEND_MM_SRUN_FREE_COUNTER_MASK as zend_mm_page_info)
                        >> ZEND_MM_SRUN_FREE_COUNTER_OFFSET
                        == bin_elements[bin_num as usize]
                    {
                        zend_mm_free_pages_ex(
                            heap,
                            chunk,
                            i,
                            pages_count as uint32_t,
                            0 as ::core::ffi::c_int,
                        );
                        collected = collected.wrapping_add(pages_count as size_t);
                    } else {
                        (*chunk).map[i as usize] = (ZEND_MM_IS_SRUN
                            | (bin_num << ZEND_MM_SRUN_BIN_NUM_OFFSET)
                                as ::core::ffi::c_uint) as zend_mm_page_info;
                    }
                    i = i.wrapping_add(bin_pages[bin_num as usize]);
                } else {
                    i = i
                        .wrapping_add(
                            ((info & ZEND_MM_LRUN_PAGES_MASK as zend_mm_page_info)
                                >> ZEND_MM_LRUN_PAGES_OFFSET) as uint32_t,
                        );
                }
            } else {
                i = i.wrapping_add(1);
            }
        }
        if (*chunk).free_pages as size_t
            == ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
            && chunk != (*heap).main_chunk
        {
            let mut next_chunk: *mut zend_mm_chunk = (*chunk).next;
            zend_mm_delete_chunk(heap, chunk);
            chunk = next_chunk;
        } else {
            chunk = (*chunk).next;
        }
        if !(chunk != (*heap).main_chunk) {
            break;
        }
    }
    return collected.wrapping_mul(ZEND_MM_PAGE_SIZE as size_t);
}
unsafe extern "C" fn zend_mm_check_freelists(mut heap: *mut zend_mm_heap) {
    let mut bin_num: uint32_t = 0 as uint32_t;
    while bin_num < ZEND_MM_BINS as uint32_t {
        let mut slot: *mut zend_mm_free_slot = (*heap).free_slot[bin_num as usize];
        while crate::zend_type_core::ptr_is_present(slot.is_null()) {
            slot = zend_mm_get_next_free_slot(heap, bin_num, slot);
        }
        bin_num = bin_num.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_shutdown(
    mut heap: *mut zend_mm_heap,
    mut full: bool,
    mut silent: bool,
) {
    let mut p: *mut zend_mm_chunk = ::core::ptr::null_mut::<zend_mm_chunk>();
    let mut list: *mut zend_mm_huge_list = ::core::ptr::null_mut::<zend_mm_huge_list>();
    if crate::zend_type_core::value_is_nonzero((*heap).use_custom_heap) {
        if (*heap).custom_heap._malloc
            == Some(
                tracked_malloc
                    as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            )
        {
            if silent {
                tracked_free_all(heap);
            }
            (*heap).max_allocs = 0 as uint64_t;
            zend_hash_clean((*heap).c2rust_unnamed.tracked_allocs);
            if full {
                zend_hash_destroy((*heap).c2rust_unnamed.tracked_allocs);
                free((*heap).c2rust_unnamed.tracked_allocs as *mut ::core::ffi::c_void);
                (*heap).custom_heap._free = Some(
                    __zend_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
            }
            (*heap).size = 0 as size_t;
            (*heap).real_size = 0 as size_t;
        }
        let mut shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()> = (*heap)
            .custom_heap
            ._shutdown;
        if full {
            (*heap)
                .custom_heap
                ._free
                .expect("non-null function pointer")(heap as *mut ::core::ffi::c_void);
        }
        if shutdown.is_some() {
            shutdown.expect("non-null function pointer")(full, silent);
        }
        return;
    }
    list = (*heap).huge_list;
    (*heap).huge_list = ::core::ptr::null_mut::<zend_mm_huge_list>();
    while crate::zend_type_core::ptr_is_present(list.is_null()) {
        let mut q: *mut zend_mm_huge_list = list;
        list = (*list).next;
        zend_mm_chunk_free(heap, (*q).ptr, (*q).size);
    }
    p = (*(*heap).main_chunk).next;
    while p != (*heap).main_chunk {
        let mut q_0: *mut zend_mm_chunk = (*p).next;
        (*p).next = (*heap).cached_chunks;
        (*heap).cached_chunks = p;
        p = q_0;
        (*heap).chunks_count -= 1;
        (*heap).cached_chunks_count += 1;
    }
    if full {
        while crate::zend_type_core::ptr_is_present((*heap).cached_chunks.is_null()) {
            p = (*heap).cached_chunks;
            (*heap).cached_chunks = (*p).next;
            zend_mm_chunk_free(heap, p as *mut ::core::ffi::c_void, ZEND_MM_CHUNK_SIZE);
        }
        zend_mm_chunk_free(
            heap,
            (*heap).main_chunk as *mut ::core::ffi::c_void,
            ZEND_MM_CHUNK_SIZE,
        );
    } else {
        (*heap).avg_chunks_count = ((*heap).avg_chunks_count
            + (*heap).peak_chunks_count as ::core::ffi::c_double) / 2.0f64;
        while (*heap).cached_chunks_count as ::core::ffi::c_double + 0.9f64
            > (*heap).avg_chunks_count && crate::zend_type_core::ptr_is_present((*heap).cached_chunks.is_null())
        {
            p = (*heap).cached_chunks;
            (*heap).cached_chunks = (*p).next;
            zend_mm_chunk_free(heap, p as *mut ::core::ffi::c_void, ZEND_MM_CHUNK_SIZE);
            (*heap).cached_chunks_count -= 1;
        }
        p = (*heap).cached_chunks;
        while crate::zend_type_core::ptr_is_present(p.is_null()) {
            let mut q_1: *mut zend_mm_chunk = (*p).next;
            memset(
                p as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<zend_mm_chunk>() as size_t,
            );
            (*p).next = q_1;
            p = q_1;
        }
        p = (*heap).main_chunk;
        (*p).heap = &raw mut (*p).heap_slot;
        (*p).next = p;
        (*p).prev = p;
        (*p).free_pages = ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
            as uint32_t;
        (*p).free_tail = ZEND_MM_FIRST_PAGE as uint32_t;
        (*p).num = 0 as uint32_t;
        (*heap).peak = 0 as size_t;
        (*heap).size = (*heap).peak;
        memset(
            &raw mut (*heap).free_slot as *mut *mut zend_mm_free_slot
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[*mut zend_mm_free_slot; 30]>() as size_t,
        );
        (*heap).real_size = (((*heap).cached_chunks_count + 1 as ::core::ffi::c_int)
            as size_t)
            .wrapping_mul(ZEND_MM_CHUNK_SIZE);
        (*heap).real_peak = (((*heap).cached_chunks_count + 1 as ::core::ffi::c_int)
            as size_t)
            .wrapping_mul(ZEND_MM_CHUNK_SIZE);
        (*heap).chunks_count = 1 as ::core::ffi::c_int;
        (*heap).peak_chunks_count = 1 as ::core::ffi::c_int;
        (*heap).last_chunks_delete_boundary = 0 as ::core::ffi::c_int;
        (*heap).last_chunks_delete_count = 0 as ::core::ffi::c_int;
        memset(
            &raw mut (*p).free_map as *mut zend_mm_bitset as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<zend_mm_page_map>() as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[zend_mm_page_info; 512]>() as size_t,
                ),
        );
        (*p).free_map[0 as ::core::ffi::c_int as usize] = (((1 as ::core::ffi::c_long)
            << ZEND_MM_FIRST_PAGE) - 1 as ::core::ffi::c_long) as zend_mm_bitset;
        (*p).map[0 as ::core::ffi::c_int as usize] = (ZEND_MM_IS_LRUN
            | (1 as ::core::ffi::c_int) << ZEND_MM_LRUN_PAGES_OFFSET)
            as zend_mm_page_info;
        zend_mm_refresh_key(heap);
    };
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mm_alloc(
    mut heap: *mut zend_mm_heap,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return zend_mm_alloc_heap(heap, size);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mm_free(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) {
    zend_mm_free_heap(heap, ptr);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mm_realloc(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return zend_mm_realloc_heap(heap, ptr, size, 0 as ::core::ffi::c_int != 0, size);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mm_realloc2(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    return zend_mm_realloc_heap(
        heap,
        ptr,
        size,
        1 as ::core::ffi::c_int != 0,
        copy_size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mm_block_size(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) -> size_t {
    if (crate::zend_type_core::value_is_nonzero((*heap).use_custom_heap)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*heap).custom_heap._malloc
            == Some(
                tracked_malloc
                    as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            )
        {
            let mut h: zend_ulong = ptr as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2;
            let mut size_zv: *mut zval = zend_hash_index_find(
                (*heap).c2rust_unnamed.tracked_allocs,
                h,
            ) as *mut zval;
            if crate::zend_type_core::ptr_is_present(size_zv.is_null()) {
                return (*size_zv).value.lval as size_t;
            }
        } else if (*heap).custom_heap._malloc
            != Some(
                poison_malloc as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            )
        {
            return 0 as size_t
        }
    }
    return zend_mm_size(heap, ptr);
}
static mut alloc_globals: zend_alloc_globals = _zend_alloc_globals {
    mm_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
};
#[no_mangle]
pub unsafe extern "C" fn is_zend_mm() -> bool {
    return crate::zend_type_core::value_is_zero((*alloc_globals.mm_heap).use_custom_heap);
}
#[no_mangle]
pub unsafe extern "C" fn is_zend_ptr(mut ptr: *const ::core::ffi::c_void) -> bool {
    if crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap) {
        if (*alloc_globals.mm_heap).custom_heap._malloc
            == Some(
                tracked_malloc
                    as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            )
        {
            let mut h: zend_ulong = ptr as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2;
            let mut size_zv: *mut zval = zend_hash_index_find(
                (*alloc_globals.mm_heap).c2rust_unnamed.tracked_allocs,
                h,
            ) as *mut zval;
            if crate::zend_type_core::ptr_is_present(size_zv.is_null()) {
                return 1 as ::core::ffi::c_int != 0;
            }
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::ptr_is_present((*alloc_globals.mm_heap).main_chunk.is_null()) {
        let mut chunk: *mut zend_mm_chunk = (*alloc_globals.mm_heap).main_chunk;
        loop {
            if ptr >= chunk as *mut ::core::ffi::c_void as *const ::core::ffi::c_void
                && ptr
                    < (chunk as *mut ::core::ffi::c_char)
                        .offset(ZEND_MM_CHUNK_SIZE as isize) as *mut ::core::ffi::c_void
                        as *const ::core::ffi::c_void
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            chunk = (*chunk).next;
            if !(chunk != (*alloc_globals.mm_heap).main_chunk) {
                break;
            }
        }
    }
    let mut block: *mut zend_mm_huge_list = (*alloc_globals.mm_heap).huge_list;
    while crate::zend_type_core::ptr_is_present(block.is_null()) {
        if ptr >= (*block).ptr as *const ::core::ffi::c_void
            && ptr
                < ((*block).ptr as *mut ::core::ffi::c_char)
                    .offset((*block).size as isize) as *mut ::core::ffi::c_void
                    as *const ::core::ffi::c_void
        {
            return 1 as ::core::ffi::c_int != 0;
        }
        block = (*block).next;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_160() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(160 as size_t);
    }
    if (160 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 12 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_640() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(640 as size_t);
    }
    if (640 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 20 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_896() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(896 as size_t);
    }
    if (896 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 22 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_3072() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(3072 as size_t);
    }
    if (3072 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 29 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_16() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(16 as size_t);
    }
    if (16 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_2560() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(2560 as size_t);
    }
    if (2560 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 28 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_2048() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(2048 as size_t);
    }
    if (2048 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 27 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_1792() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(1792 as size_t);
    }
    if (1792 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 26 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_1536() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(1536 as size_t);
    }
    if (1536 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 25 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_1280() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(1280 as size_t);
    }
    if (1280 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 24 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_1024() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(1024 as size_t);
    }
    if (1024 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 23 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_768() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(768 as size_t);
    }
    if (768 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 21 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_512() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(512 as size_t);
    }
    if (512 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 19 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_448() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(448 as size_t);
    }
    if (448 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 18 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_384() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(384 as size_t);
    }
    if (384 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 17 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_320() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(320 as size_t);
    }
    if (320 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 16 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_256() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(256 as size_t);
    }
    if (256 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 15 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_224() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(224 as size_t);
    }
    if (224 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 14 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_192() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(192 as size_t);
    }
    if (192 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 13 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_128() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(128 as size_t);
    }
    if (128 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 11 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_112() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(112 as size_t);
    }
    if (112 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 10 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_96() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(96 as size_t);
    }
    if (96 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 9 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_80() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(80 as size_t);
    }
    if (80 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_64() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(64 as size_t);
    }
    if (64 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 7 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_56() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(56 as size_t);
    }
    if (56 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 6 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_48() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(48 as size_t);
    }
    if (48 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 5 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_40() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(40 as size_t);
    }
    if (40 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 4 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_32() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(32 as size_t);
    }
    if (32 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 3 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_24() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(24 as size_t);
    }
    if (24 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_8() -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(8 as size_t);
    }
    if (8 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        return _emalloc_16();
    }
    return zend_mm_alloc_small(alloc_globals.mm_heap, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_large(mut size: size_t) -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(size);
    }
    return zend_mm_alloc_large_ex(alloc_globals.mm_heap, size);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc_huge(mut size: size_t) -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(size);
    }
    return zend_mm_alloc_huge(alloc_globals.mm_heap, size);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_192(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (192 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 13 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_56(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (56 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 6 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_64(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (64 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 7 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_80(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (80 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_96(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (96 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 9 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_112(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (112 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 10 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_128(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (128 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 11 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_160(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (160 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 12 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_224(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (224 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 14 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_256(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (256 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 15 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_320(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (320 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 16 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_384(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (384 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 17 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_448(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (448 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 18 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_512(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (512 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 19 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_640(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (640 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 20 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_768(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (768 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 21 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_896(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (896 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 22 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_1024(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (1024 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 23 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_1280(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (1280 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 24 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_48(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (48 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 5 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_1792(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (1792 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 26 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_2048(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (2048 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 27 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_2560(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (2560 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 28 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_3072(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (3072 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 29 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_8(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (8 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_16(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (16 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_24(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (24 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_32(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (32 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 3 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_40(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (40 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 4 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_1536(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    if (1536 as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        _efree_16(ptr);
        return;
    }
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    if !((*chunk).heap == alloc_globals.mm_heap) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_small(alloc_globals.mm_heap, ptr, 25 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn _efree_large(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    let mut page_offset: size_t = ptr as size_t
        & ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t);
    let mut chunk: *mut zend_mm_chunk = (ptr as size_t
        & !((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t)
            .wrapping_sub(1 as size_t)) as *mut zend_mm_chunk;
    let mut page_num: ::core::ffi::c_int = page_offset
        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as ::core::ffi::c_int;
    let mut pages_count: uint32_t = (size
        .wrapping_add(
            (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int) as size_t,
        )
        & !(4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as size_t)
        .wrapping_div(ZEND_MM_PAGE_SIZE as size_t) as uint32_t;
    if !((*chunk).heap == alloc_globals.mm_heap
        && page_offset
            & (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int) as size_t == 0 as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_mm_panic(
            b"zend_mm_heap corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_mm_free_large(
        alloc_globals.mm_heap,
        chunk,
        page_num,
        pages_count as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _efree_huge(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    zend_mm_free_huge(alloc_globals.mm_heap, ptr);
}
#[no_mangle]
pub unsafe extern "C" fn _emalloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._malloc
            .expect("non-null function pointer")(size);
    }
    return zend_mm_alloc_heap(alloc_globals.mm_heap, size);
}
#[no_mangle]
pub unsafe extern "C" fn _efree(mut ptr: *mut ::core::ffi::c_void) {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*alloc_globals.mm_heap)
            .custom_heap
            ._free
            .expect("non-null function pointer")(ptr);
        return;
    }
    zend_mm_free_heap(alloc_globals.mm_heap, ptr);
}
#[no_mangle]
pub unsafe extern "C" fn _erealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._realloc
            .expect("non-null function pointer")(ptr, size);
    }
    return zend_mm_realloc_heap(
        alloc_globals.mm_heap,
        ptr,
        size,
        0 as ::core::ffi::c_int != 0,
        size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _erealloc2(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    if (crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return (*alloc_globals.mm_heap)
            .custom_heap
            ._realloc
            .expect("non-null function pointer")(ptr, size);
    }
    return zend_mm_realloc_heap(
        alloc_globals.mm_heap,
        ptr,
        size,
        1 as ::core::ffi::c_int != 0,
        copy_size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _zend_mem_block_size(
    mut ptr: *mut ::core::ffi::c_void,
) -> size_t {
    return _zend_mm_block_size(alloc_globals.mm_heap, ptr);
}
#[no_mangle]
pub unsafe extern "C" fn _safe_emalloc(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = size;
    let mut __offset: size_t = offset;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    return _emalloc(actual_size);
}
#[no_mangle]
pub unsafe extern "C" fn _safe_malloc(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = size;
    let mut __offset: size_t = offset;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    return if 1 as ::core::ffi::c_int != 0 {
        __zend_malloc(actual_size)
    } else {
        _emalloc(actual_size)
    };
}
#[no_mangle]
pub unsafe extern "C" fn _safe_erealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = size;
    let mut __offset: size_t = offset;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    return _erealloc(ptr, actual_size);
}
#[no_mangle]
pub unsafe extern "C" fn _safe_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = size;
    let mut __offset: size_t = offset;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    return if 1 as ::core::ffi::c_int != 0 {
        __zend_realloc(ptr, actual_size)
    } else {
        _erealloc(ptr, actual_size)
    };
}
#[no_mangle]
pub unsafe extern "C" fn _ecalloc(
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = size;
    let mut __offset: size_t = 0 as size_t;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    p = _emalloc(actual_size);
    memset(p, 0 as ::core::ffi::c_int, actual_size);
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn _estrdup(
    mut s: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut length: size_t = 0;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    length = strlen(s);
    if (length.wrapping_add(1 as size_t) == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 1] = [length as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (1 * %zu + 1)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    p = _emalloc(length.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
    memcpy(
        p as *mut ::core::ffi::c_void,
        s as *const ::core::ffi::c_void,
        length.wrapping_add(1 as size_t),
    );
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn _estrndup(
    mut s: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (length.wrapping_add(1 as size_t) == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 1] = [length as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (1 * %zu + 1)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    p = _emalloc(length.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
    memcpy(p as *mut ::core::ffi::c_void, s as *const ::core::ffi::c_void, length);
    *p.offset(length as isize) = 0 as ::core::ffi::c_char;
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn zend_strndup(
    mut s: *const ::core::ffi::c_char,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (length.wrapping_add(1 as size_t) == 0 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 1] = [length as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (1 * %zu + 1)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    p = malloc(length.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
    if crate::zend_type_core::ptr_is_absent(p.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_out_of_memory();
    }
    if (crate::zend_type_core::value_is_nonzero(length)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        memcpy(p as *mut ::core::ffi::c_void, s as *const ::core::ffi::c_void, length);
    }
    *p.offset(length as isize) = 0 as ::core::ffi::c_char;
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn _femalloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut __was_fallible: bool = (*alloc_globals.mm_heap).fallible;
    (*alloc_globals.mm_heap).fallible = true_0 != 0;
    let mut __result: *mut ::core::ffi::c_void = _emalloc(size);
    (*alloc_globals.mm_heap).fallible = __was_fallible;
    return __result;
}
#[no_mangle]
pub unsafe extern "C" fn _fecalloc(
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = _safe_femalloc(nmemb, size, 0 as size_t);
    if crate::zend_type_core::ptr_is_absent(p.is_null()) {
        return NULL_0;
    }
    memset(p, 0 as ::core::ffi::c_int, nmemb.wrapping_mul(size));
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn _ferealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut __was_fallible: bool = (*alloc_globals.mm_heap).fallible;
    (*alloc_globals.mm_heap).fallible = true_0 != 0;
    let mut __result: *mut ::core::ffi::c_void = _erealloc(ptr, size);
    (*alloc_globals.mm_heap).fallible = __was_fallible;
    return __result;
}
#[no_mangle]
pub unsafe extern "C" fn _ferealloc2(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut copy_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut __was_fallible: bool = (*alloc_globals.mm_heap).fallible;
    (*alloc_globals.mm_heap).fallible = true_0 != 0;
    let mut __result: *mut ::core::ffi::c_void = _erealloc2(ptr, size, copy_size);
    (*alloc_globals.mm_heap).fallible = __was_fallible;
    return __result;
}
#[no_mangle]
pub unsafe extern "C" fn _safe_femalloc(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut __was_fallible: bool = (*alloc_globals.mm_heap).fallible;
    (*alloc_globals.mm_heap).fallible = true_0 != 0;
    let mut __result: *mut ::core::ffi::c_void = _safe_emalloc(nmemb, size, offset);
    (*alloc_globals.mm_heap).fallible = __was_fallible;
    return __result;
}
#[no_mangle]
pub unsafe extern "C" fn _safe_ferealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> *mut ::core::ffi::c_void {
    let mut __was_fallible: bool = (*alloc_globals.mm_heap).fallible;
    (*alloc_globals.mm_heap).fallible = true_0 != 0;
    let mut __result: *mut ::core::ffi::c_void = _safe_erealloc(
        ptr,
        nmemb,
        size,
        offset,
    );
    (*alloc_globals.mm_heap).fallible = __was_fallible;
    return __result;
}
unsafe extern "C" fn scale_by_percent(
    mut value: size_t,
    mut percent: zend_long,
) -> size_t {
    if crate::zend_type_core::value_is_nonpositive(percent) {
        return 0 as size_t;
    }
    let mut p: size_t = percent as size_t;
    let mut q: size_t = value.wrapping_div(100 as size_t);
    let mut r: size_t = value.wrapping_rem(100 as size_t);
    if q > (SIZE_MAX as size_t).wrapping_div(p) {
        return SIZE_MAX as size_t;
    }
    let mut hi: size_t = q.wrapping_mul(p);
    let mut lo: size_t = r
        .wrapping_mul(p.wrapping_div(100 as size_t))
        .wrapping_add(
            r.wrapping_mul(p.wrapping_rem(100 as size_t)).wrapping_div(100 as size_t),
        );
    if hi > (SIZE_MAX as size_t).wrapping_sub(lo) {
        return SIZE_MAX as size_t;
    }
    return hi.wrapping_add(lo);
}
unsafe extern "C" fn zend_mm_update_hard_limit(mut heap: *mut zend_mm_heap) {
    let mut percent: zend_long = (*heap).hard_limit_percent;
    if percent == -(1 as ::core::ffi::c_int) as zend_long {
        if (*heap).limit
            > (1 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t
        {
            let mut offset: size_t = (1 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t;
            if ZEND_MM_LIMIT_MAX.wrapping_sub((*heap).limit) < offset {
                (*heap).hard_limit = ZEND_MM_LIMIT_MAX;
            } else {
                (*heap).hard_limit = (*heap).limit.wrapping_add(offset);
            }
            return;
        }
        percent = 200 as zend_long;
    }
    let mut hard_limit: size_t = scale_by_percent((*heap).limit, percent);
    if hard_limit > ZEND_MM_LIMIT_MAX {
        hard_limit = ZEND_MM_LIMIT_MAX;
    }
    (*heap).hard_limit = hard_limit;
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_memory_limit(mut memory_limit: size_t) -> zend_result {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    if memory_limit > ZEND_MM_LIMIT_MAX {
        memory_limit = ZEND_MM_LIMIT_MAX;
    }
    if (memory_limit < (*heap).real_size) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if memory_limit
            >= (*heap)
                .real_size
                .wrapping_sub(
                    ((*heap).cached_chunks_count as size_t)
                        .wrapping_mul(ZEND_MM_CHUNK_SIZE),
                )
        {
            loop {
                let mut p: *mut zend_mm_chunk = (*heap).cached_chunks;
                (*heap).cached_chunks = (*p).next;
                zend_mm_chunk_free(
                    heap,
                    p as *mut ::core::ffi::c_void,
                    ZEND_MM_CHUNK_SIZE,
                );
                (*heap).cached_chunks_count -= 1;
                (*heap).real_size = (*heap).real_size.wrapping_sub(ZEND_MM_CHUNK_SIZE);
                if !(memory_limit < (*heap).real_size) {
                    break;
                }
            }
            (*heap).limit = memory_limit;
            zend_mm_update_hard_limit(heap);
            return SUCCESS;
        }
        return FAILURE;
    }
    (*heap).limit = memory_limit;
    zend_mm_update_hard_limit(heap);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_memory_hard_limit_percent(
    mut percent: zend_long,
) -> zend_result {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    if percent < 100 as zend_long && percent != -(1 as ::core::ffi::c_int) as zend_long {
        return FAILURE;
    }
    if (*heap).real_size > (*heap).limit {
        return FAILURE;
    }
    (*heap).hard_limit_percent = percent;
    zend_mm_update_hard_limit(heap);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_alloc_in_memory_limit_error_reporting() -> bool {
    return crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).overflow);
}
#[no_mangle]
pub unsafe extern "C" fn zend_memory_usage(mut real_usage: bool) -> size_t {
    if real_usage {
        return (*alloc_globals.mm_heap).real_size
    } else {
        let mut usage: size_t = (*alloc_globals.mm_heap).size;
        return usage;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_memory_peak_usage(mut real_usage: bool) -> size_t {
    if real_usage {
        return (*alloc_globals.mm_heap).real_peak
    } else {
        return (*alloc_globals.mm_heap).peak
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_memory_reset_peak_usage() {
    (*alloc_globals.mm_heap).real_peak = (*alloc_globals.mm_heap).real_size;
    (*alloc_globals.mm_heap).peak = (*alloc_globals.mm_heap).size;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_set_max_allocs(mut max_allocs: uint64_t) {
    (*alloc_globals.mm_heap).max_allocs = max_allocs;
    zend_mm_max_allocs_reached = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_max_allocs_hit() -> bool {
    return zend_mm_max_allocs_reached;
}
#[no_mangle]
pub unsafe extern "C" fn shutdown_memory_manager(
    mut silent: bool,
    mut full_shutdown: bool,
) {
    zend_mm_shutdown(alloc_globals.mm_heap, full_shutdown, silent);
}
/// Round 506: the cached-chunk trimming half of
/// zend_mm_shutdown (Zend/zend_alloc.c:2663-2672), without
/// reclaiming active allocations: update the average chunk
/// count from the peak, free cached chunks beyond the
/// average, and reset the peak to the active chunk count.
/// php_request_shutdown runs the full shutdown_memory_manager
/// (main/main.c:2083), which also moves every active chunk
/// into the cache and reinitializes the heap; the harness
/// cannot do that in server mode — its per-process Once state
/// (interned-string table, module registry, ini hash) points
/// into heap chunks and the next served request corrupts
/// (probed: second request dies). Trimming only the cached
/// chunks keeps real_size from staying at the high-water mark
/// across served requests, which is what gh24777 needs: after
/// heavy requests the cached chunks are freed down to the
/// average, so a later huge allocation fits under the limit
/// (check_limit can also free the rest). Called from the
/// harness request tail in server mode, followed by
/// zend_set_memory_limit(PG(memory_limit)) like
/// php_request_shutdown (main/main.c:2092).
pub unsafe fn zend_mm_trim_cached_chunks() {
    let heap = alloc_globals.mm_heap;
    if crate::zend_type_core::ptr_is_absent(heap.is_null()) {
        return;
    }
    (*heap).avg_chunks_count =
        ((*heap).avg_chunks_count + (*heap).peak_chunks_count as f64) / 2.0;
    while (*heap).cached_chunks_count as f64 + 0.9 > (*heap).avg_chunks_count
        && crate::zend_type_core::ptr_is_present((*heap).cached_chunks.is_null())
    {
        let p = (*heap).cached_chunks;
        (*heap).cached_chunks = (*p).next;
        zend_mm_chunk_free(heap, p as *mut ::core::ffi::c_void, ZEND_MM_CHUNK_SIZE);
        (*heap).cached_chunks_count -= 1;
        (*heap).real_size = (*heap).real_size.wrapping_sub(ZEND_MM_CHUNK_SIZE);
    }
    (*heap).peak_chunks_count = (*heap).chunks_count;
}
/// Round 506: force the heap soft/hard limit without
/// zend_set_memory_limit's below-current-usage failure path.
/// The harness server tail lifts the limit for the next
/// request's startup region (see harness request_tail) and
/// re-applies PG(memory_limit) before execution; real_size
/// may already exceed it from leaked startup allocations, in
/// which case zend_set_memory_limit would refuse and leave
/// the script unlimited.
pub unsafe fn zend_mm_force_memory_limit(memory_limit: usize) {
    let heap = alloc_globals.mm_heap;
    if crate::zend_type_core::ptr_is_absent(heap.is_null()) {
        return;
    }
    (*heap).limit = memory_limit.min(ZEND_MM_LIMIT_MAX);
    zend_mm_update_hard_limit(heap);
}
#[no_mangle]
pub unsafe extern "C" fn refresh_memory_manager() {
    zend_mm_refresh_key_child(alloc_globals.mm_heap);
}
unsafe extern "C" fn zend_out_of_memory() -> ! {
    fprintf(stderr, b"Out of memory\n\0" as *const u8 as *const ::core::ffi::c_char);
    exit(1 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn tracked_add(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut size_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut h: zend_ulong = ptr as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2;
    let mut __z: *mut zval = &raw mut size_zv;
    (*__z).value.lval = size as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_hash_index_add_new((*heap).c2rust_unnamed.tracked_allocs, h, &raw mut size_zv);
}
#[inline(always)]
unsafe extern "C" fn tracked_get_size_zv(
    mut heap: *mut zend_mm_heap,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut h: zend_ulong = ptr as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2;
    let mut size_zv: *mut zval = zend_hash_index_find(
        (*heap).c2rust_unnamed.tracked_allocs,
        h,
    ) as *mut zval;
    return size_zv;
}
#[inline(always)]
unsafe extern "C" fn tracked_check_limit(
    mut heap: *mut zend_mm_heap,
    mut add_size: size_t,
) -> zend_result {
    return zend_mm_check_limit(
        heap,
        add_size,
        false_0 != 0,
        ::core::ptr::null_mut::<bool>(),
    );
}
#[inline(never)]
unsafe extern "C" fn tracked_max_allocs_error(
    mut heap: *mut zend_mm_heap,
    mut add_size: size_t,
) -> zend_result {
    zend_mm_max_allocs_reached = true_0 != 0;
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long == 0
    {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let oom_args: [u64; 2] = [(*heap).limit as u64, add_size as u64];
        zend_mm_delayed_error(
            b"Allowed memory size of %zu bytes exhausted (tried to allocate %zu bytes)\0"
                as *const u8 as *const ::core::ffi::c_char,
            oom_args[0] as size_t,
            oom_args[1] as size_t,
        );
    }
    return (if crate::zend_type_core::value_is_nonzero((*heap).fallible as ::core::ffi::c_int) {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn tracked_check_max_allocs(
    mut heap: *mut zend_mm_heap,
    mut add_size: size_t,
) -> zend_result {
    if (crate::zend_type_core::value_is_nonzero((*heap).max_allocs)
        && {
            (*heap).max_allocs = (*heap).max_allocs.wrapping_sub(1);
            crate::zend_type_core::value_is_zero((*heap).max_allocs)
        }) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return tracked_max_allocs_error(heap, add_size);
    }
    return SUCCESS;
}
unsafe extern "C" fn tracked_malloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    if (tracked_check_limit(heap, size) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return NULL_0;
    }
    if (tracked_check_max_allocs(heap, size) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return NULL_0;
    }
    let mut ptr: *mut ::core::ffi::c_void = malloc(size);
    if crate::zend_type_core::ptr_is_absent(ptr.is_null()) {
        zend_out_of_memory();
    }
    tracked_add(heap, ptr, size);
    (*heap).size = (*heap).size.wrapping_add(size);
    (*heap).real_size = (*heap).size;
    return ptr;
}
unsafe extern "C" fn tracked_free(mut ptr: *mut ::core::ffi::c_void) {
    if crate::zend_type_core::ptr_is_absent(ptr.is_null()) {
        return;
    }
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    let mut size_zv: *mut zval = tracked_get_size_zv(heap, ptr);
    (*heap).size = (*heap).size.wrapping_sub((*size_zv).value.lval as size_t);
    (*heap).real_size = (*heap).size;
    zend_hash_del_bucket((*heap).c2rust_unnamed.tracked_allocs, size_zv as *mut Bucket);
    free(ptr);
}
unsafe extern "C" fn tracked_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut new_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    let mut old_size_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut old_size: size_t = 0 as size_t;
    if crate::zend_type_core::ptr_is_present(ptr.is_null()) {
        old_size_zv = tracked_get_size_zv(heap, ptr);
        old_size = (*old_size_zv).value.lval as size_t;
    }
    if new_size > old_size {
        if (tracked_check_limit(heap, new_size.wrapping_sub(old_size))
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return NULL_0;
        }
        if (tracked_check_max_allocs(heap, new_size.wrapping_sub(old_size))
            as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return NULL_0;
        }
    }
    if crate::zend_type_core::ptr_is_present(old_size_zv.is_null()) {
        zend_hash_del_bucket(
            (*heap).c2rust_unnamed.tracked_allocs,
            old_size_zv as *mut Bucket,
        );
    }
    ptr = __zend_realloc(ptr, new_size);
    tracked_add(heap, ptr, new_size);
    (*heap).size = (*heap).size.wrapping_add(new_size.wrapping_sub(old_size));
    (*heap).real_size = (*heap).size;
    return ptr;
}
unsafe extern "C" fn tracked_free_all(mut heap: *mut zend_mm_heap) {
    let mut tracked_allocs: *mut HashTable = (*heap).c2rust_unnamed.tracked_allocs;
    let mut h: zend_ulong = 0;
    let mut __ht: *const HashTable = tracked_allocs;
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
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            h = __h;
            let mut ptr: *mut ::core::ffi::c_void = (h << ZEND_MM_ALIGNMENT_LOG2)
                as uintptr_t as *mut ::core::ffi::c_void;
            free(ptr);
        }
        _count = _count.wrapping_sub(1);
    }
}
unsafe extern "C" fn poison_malloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    if (SIZE_MAX as size_t)
        .wrapping_sub(
            ((*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int) as size_t,
        ) < size
    {
        zend_mm_panic(
            b"Integer overflow in memory allocation\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    size = size
        .wrapping_add(
            ((*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int) as size_t,
        );
    let mut ptr: *mut ::core::ffi::c_void = zend_mm_alloc_heap(heap, size);
    if crate::zend_type_core::ptr_is_present(ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (*heap).c2rust_unnamed.debug.poison_alloc {
            memset(
                ptr,
                (*heap).c2rust_unnamed.debug.poison_alloc_value as ::core::ffi::c_int,
                size,
            );
        }
        ptr = (ptr as *mut ::core::ffi::c_char)
            .offset((*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void;
    }
    return ptr;
}
unsafe extern "C" fn poison_free(mut ptr: *mut ::core::ffi::c_void) {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    if crate::zend_type_core::ptr_is_present(ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (ptr == heap as *mut ::core::ffi::c_void) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return;
        }
        ptr = (ptr as *mut ::core::ffi::c_char)
            .offset(
                -((*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int as isize),
            ) as *mut ::core::ffi::c_void;
        let mut size: size_t = zend_mm_size(heap, ptr);
        if (*heap).c2rust_unnamed.debug.poison_free {
            memset(
                ptr,
                (*heap).c2rust_unnamed.debug.poison_free_value as ::core::ffi::c_int,
                size,
            );
        }
    }
    zend_mm_free_heap(heap, ptr);
}
unsafe extern "C" fn poison_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    let mut new: *mut ::core::ffi::c_void = poison_malloc(size);
    if crate::zend_type_core::ptr_is_present(ptr.is_null()) {
        let mut oldsize: size_t = zend_mm_size(
            heap,
            (ptr as *mut ::core::ffi::c_char)
                .offset(
                    -((*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int
                        as isize),
                ) as *mut ::core::ffi::c_void,
        );
        oldsize = oldsize
            .wrapping_sub(
                (2 as ::core::ffi::c_int
                    * (*heap).c2rust_unnamed.debug.padding as ::core::ffi::c_int)
                    as size_t,
            );
        memcpy(new, ptr, if oldsize < size { oldsize } else { size });
        poison_free(ptr);
    }
    return new;
}
unsafe extern "C" fn poison_gc() -> size_t {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    let mut _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void> = None;
    let mut _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> = None;
    let mut _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    > = None;
    let mut _gc: Option<unsafe extern "C" fn() -> size_t> = None;
    let mut _shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()> = None;
    zend_mm_get_custom_handlers_ex(
        heap,
        &raw mut _malloc,
        &raw mut _free,
        &raw mut _realloc,
        &raw mut _gc,
        &raw mut _shutdown,
    );
    zend_mm_set_custom_handlers_ex(heap, None, None, None, None, None);
    let mut collected: size_t = zend_mm_gc(heap);
    zend_mm_set_custom_handlers_ex(heap, _malloc, _free, _realloc, _gc, _shutdown);
    return collected;
}
unsafe extern "C" fn poison_shutdown(mut full: bool, mut silent: bool) {
    let mut heap: *mut zend_mm_heap = alloc_globals.mm_heap;
    let mut _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void> = None;
    let mut _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> = None;
    let mut _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    > = None;
    let mut _gc: Option<unsafe extern "C" fn() -> size_t> = None;
    let mut _shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()> = None;
    zend_mm_get_custom_handlers_ex(
        heap,
        &raw mut _malloc,
        &raw mut _free,
        &raw mut _realloc,
        &raw mut _gc,
        &raw mut _shutdown,
    );
    zend_mm_set_custom_handlers_ex(heap, None, None, None, None, None);
    if (*heap).c2rust_unnamed.debug.check_freelists_on_shutdown {
        zend_mm_check_freelists(heap);
    }
    zend_mm_shutdown(heap, full, silent);
    if !full {
        zend_mm_set_custom_handlers_ex(heap, _malloc, _free, _realloc, _gc, _shutdown);
    }
}
unsafe extern "C" fn poison_enable(
    mut heap: *mut zend_mm_heap,
    mut parameters: *mut ::core::ffi::c_char,
) {
    let mut tmp: *mut ::core::ffi::c_char = parameters;
    let mut end: *mut ::core::ffi::c_char = tmp.offset(strlen(tmp) as isize);
    while *tmp as ::core::ffi::c_int == ' ' as i32
        || *tmp as ::core::ffi::c_int == '\t' as i32
        || *tmp as ::core::ffi::c_int == '\n' as i32
    {
        tmp = tmp.offset(1);
    }
    while end != tmp
        && (*end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
            == ' ' as i32
            || *end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '\t' as i32
            || *end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '\n' as i32)
    {
        end = end.offset(-1);
    }
    if tmp == end {
        return;
    }
    loop {
        let mut key: *mut ::core::ffi::c_char = tmp;
        tmp = memchr(
            tmp as *const ::core::ffi::c_void,
            '=' as i32,
            end.offset_from(tmp) as ::core::ffi::c_long as size_t,
        ) as *mut ::core::ffi::c_char;
        if crate::zend_type_core::ptr_is_absent(tmp.is_null()) {
            let mut key_len: size_t = end.offset_from(key) as ::core::ffi::c_long
                as size_t;
            fprintf(
                stderr,
                b"Unexpected EOF after ZEND_MM_DEBUG parameter '%.*s', expected '='\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                key_len as ::core::ffi::c_int,
                key,
            );
            return;
        }
        let mut key_len_0: size_t = tmp.offset_from(key) as ::core::ffi::c_long
            as size_t;
        let mut value: *mut ::core::ffi::c_char = tmp
            .offset(1 as ::core::ffi::c_int as isize);
        if key_len_0
            == strlen(b"poison_alloc\0" as *const u8 as *const ::core::ffi::c_char)
            && memcmp(
                key as *const ::core::ffi::c_void,
                b"poison_alloc\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                key_len_0,
            ) == 0
        {
            (*heap).c2rust_unnamed.debug.poison_alloc = true_0 != 0;
            (*heap).c2rust_unnamed.debug.poison_alloc_value = strtoull(
                value,
                &raw mut tmp,
                0 as ::core::ffi::c_int,
            ) as uint8_t;
        } else if key_len_0
            == strlen(b"poison_free\0" as *const u8 as *const ::core::ffi::c_char)
            && memcmp(
                key as *const ::core::ffi::c_void,
                b"poison_free\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                key_len_0,
            ) == 0
        {
            (*heap).c2rust_unnamed.debug.poison_free = true_0 != 0;
            (*heap).c2rust_unnamed.debug.poison_free_value = strtoull(
                value,
                &raw mut tmp,
                0 as ::core::ffi::c_int,
            ) as uint8_t;
        } else if key_len_0
            == strlen(b"padding\0" as *const u8 as *const ::core::ffi::c_char)
            && memcmp(
                key as *const ::core::ffi::c_void,
                b"padding\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                key_len_0,
            ) == 0
        {
            let mut padding: uint8_t = strtoull(
                value,
                &raw mut tmp,
                0 as ::core::ffi::c_int,
            ) as uint8_t;
            if (padding as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK != padding as size_t
            {
                fprintf(
                    stderr,
                    b"ZEND_MM_DEBUG padding must be a multiple of %u, %u given\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    ZEND_MM_ALIGNMENT as ::core::ffi::c_uint,
                    padding as ::core::ffi::c_uint,
                );
                return;
            }
            (*heap).c2rust_unnamed.debug.padding = padding;
        } else if key_len_0
            == strlen(
                b"check_freelists_on_shutdown\0" as *const u8
                    as *const ::core::ffi::c_char,
            )
            && memcmp(
                key as *const ::core::ffi::c_void,
                b"check_freelists_on_shutdown\0" as *const u8
                    as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                key_len_0,
            ) == 0
        {
            (*heap).c2rust_unnamed.debug.check_freelists_on_shutdown = strtoull(
                value,
                &raw mut tmp,
                0 as ::core::ffi::c_int,
            ) != 0;
        } else {
            fprintf(
                stderr,
                b"Unknown ZEND_MM_DEBUG parameter: '%.*s'\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                key_len_0 as ::core::ffi::c_int,
                key,
            );
            return;
        }
        if tmp == end {
            break;
        }
        if *tmp as ::core::ffi::c_int != ',' as i32 {
            fprintf(
                stderr,
                b"Unexpected '%c' after value of ZEND_MM_DEBUG parameter '%.*s', expected ','\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                *tmp as ::core::ffi::c_int,
                key_len_0 as ::core::ffi::c_int,
                key,
            );
            return;
        }
        tmp = tmp.offset(1);
    }
    zend_mm_set_custom_handlers_ex(
        heap,
        Some(poison_malloc as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void),
        Some(poison_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        Some(
            poison_realloc
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        Some(poison_gc as unsafe extern "C" fn() -> size_t),
        Some(poison_shutdown as unsafe extern "C" fn(bool, bool) -> ()),
    );
}
unsafe extern "C" fn alloc_globals_ctor(mut alloc_globals_0: *mut zend_alloc_globals) {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    tmp = getenv(b"USE_ZEND_ALLOC\0" as *const u8 as *const ::core::ffi::c_char);
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) && atoll(tmp) == 0 {
        tmp = getenv(b"USE_TRACKED_ALLOC\0" as *const u8 as *const ::core::ffi::c_char);
        let mut tracked: bool = crate::zend_type_core::ptr_is_present(tmp.is_null()) && atoll(tmp) != 0;
        (*alloc_globals_0).mm_heap = malloc(
            ::core::mem::size_of::<zend_mm_heap>() as size_t,
        ) as *mut zend_mm_heap;
        let mut mm_heap: *mut zend_mm_heap = (*alloc_globals_0).mm_heap;
        memset(
            mm_heap as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_mm_heap>() as size_t,
        );
        (*mm_heap).use_custom_heap = ZEND_MM_CUSTOM_HEAP_STD;
        (*mm_heap).limit = ZEND_MM_LIMIT_MAX;
        (*mm_heap).hard_limit = ZEND_MM_LIMIT_MAX;
        (*mm_heap).hard_limit_percent = -(1 as ::core::ffi::c_int) as zend_long;
        (*mm_heap).overflow = 0 as ::core::ffi::c_int;
        (*mm_heap).fallible = false_0 != 0;
        if !tracked {
            (*mm_heap).custom_heap._malloc = Some(
                __zend_malloc as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            ) as Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>;
            (*mm_heap).custom_heap._free = Some(
                __zend_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
            (*mm_heap).custom_heap._realloc = Some(
                __zend_realloc
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        size_t,
                    ) -> *mut ::core::ffi::c_void,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        size_t,
                    ) -> *mut ::core::ffi::c_void,
                >;
        } else {
            (*mm_heap).custom_heap._malloc = Some(
                tracked_malloc
                    as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
            ) as Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>;
            (*mm_heap).custom_heap._free = Some(
                tracked_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
            (*mm_heap).custom_heap._realloc = Some(
                tracked_realloc
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        size_t,
                    ) -> *mut ::core::ffi::c_void,
            )
                as Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        size_t,
                    ) -> *mut ::core::ffi::c_void,
                >;
            (*mm_heap).c2rust_unnamed.tracked_allocs = malloc(
                ::core::mem::size_of::<HashTable>() as size_t,
            ) as *mut HashTable;
            _zend_hash_init(
                (*mm_heap).c2rust_unnamed.tracked_allocs,
                1024 as uint32_t,
                None,
                1 as ::core::ffi::c_int != 0,
            );
        }
        return;
    }
    tmp = getenv(
        b"USE_ZEND_ALLOC_HUGE_PAGES\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) && atoll(tmp) != 0 {
        zend_mm_use_huge_pages = true_0 != 0;
    }
    (*alloc_globals_0).mm_heap = zend_mm_init();
    tmp = getenv(b"ZEND_MM_DEBUG\0" as *const u8 as *const ::core::ffi::c_char);
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) {
        poison_enable((*alloc_globals_0).mm_heap, tmp);
    }
}
#[no_mangle]
pub unsafe extern "C" fn start_memory_manager() {
    _real_page_size = sysconf(_SC_PAGESIZE as ::core::ffi::c_int) as size_t;
    alloc_globals_ctor(&raw mut alloc_globals);
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_set_heap(
    mut new_heap: *mut zend_mm_heap,
) -> *mut zend_mm_heap {
    let mut old_heap: *mut zend_mm_heap = ::core::ptr::null_mut::<zend_mm_heap>();
    old_heap = alloc_globals.mm_heap;
    alloc_globals.mm_heap = new_heap;
    return old_heap;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_get_heap() -> *mut zend_mm_heap {
    return alloc_globals.mm_heap;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_is_fallible() -> bool {
    return (*alloc_globals.mm_heap).fallible;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_set_fallible(mut fallible: bool) {
    (*alloc_globals.mm_heap).fallible = fallible;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_is_custom_heap(
    mut new_heap: *mut zend_mm_heap,
) -> bool {
    return crate::zend_type_core::value_is_nonzero((*alloc_globals.mm_heap).use_custom_heap);
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_set_custom_handlers(
    mut heap: *mut zend_mm_heap,
    mut _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    mut _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
) {
    zend_mm_set_custom_handlers_ex(heap, _malloc, _free, _realloc, None, None);
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_set_custom_handlers_ex(
    mut heap: *mut zend_mm_heap,
    mut _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    mut _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    mut _gc: Option<unsafe extern "C" fn() -> size_t>,
    mut _shutdown: Option<unsafe extern "C" fn(bool, bool) -> ()>,
) {
    let mut _heap: *mut zend_mm_heap = heap;
    if _malloc.is_none() && _free.is_none() && _realloc.is_none() {
        (*_heap).use_custom_heap = ZEND_MM_CUSTOM_HEAP_NONE;
    } else {
        (*_heap).use_custom_heap = ZEND_MM_CUSTOM_HEAP_STD;
        (*_heap).custom_heap._malloc = _malloc;
        (*_heap).custom_heap._free = _free;
        (*_heap).custom_heap._realloc = _realloc;
        (*_heap).custom_heap._gc = _gc;
        (*_heap).custom_heap._shutdown = _shutdown;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_get_custom_handlers(
    mut heap: *mut zend_mm_heap,
    mut _malloc: *mut Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    mut _free: *mut Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut _realloc: *mut Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
) {
    zend_mm_get_custom_handlers_ex(
        heap,
        _malloc,
        _free,
        _realloc,
        ::core::ptr::null_mut::<Option<unsafe extern "C" fn() -> size_t>>(),
        ::core::ptr::null_mut::<Option<unsafe extern "C" fn(bool, bool) -> ()>>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_get_custom_handlers_ex(
    mut heap: *mut zend_mm_heap,
    mut _malloc: *mut Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    mut _free: *mut Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut _realloc: *mut Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    mut _gc: *mut Option<unsafe extern "C" fn() -> size_t>,
    mut _shutdown: *mut Option<unsafe extern "C" fn(bool, bool) -> ()>,
) {
    let mut _heap: *mut zend_mm_heap = heap;
    if crate::zend_type_core::value_is_nonzero((*heap).use_custom_heap) {
        *_malloc = (*_heap).custom_heap._malloc;
        *_free = (*_heap).custom_heap._free;
        *_realloc = (*_heap).custom_heap._realloc;
        if crate::zend_type_core::ptr_is_present(_gc.is_null()) {
            *_gc = (*_heap).custom_heap._gc;
        }
        if crate::zend_type_core::ptr_is_present(_shutdown.is_null()) {
            *_shutdown = (*_heap).custom_heap._shutdown;
        }
    } else {
        *_malloc = None;
        *_free = None;
        *_realloc = None;
        if crate::zend_type_core::ptr_is_present(_gc.is_null()) {
            *_gc = None;
        }
        if crate::zend_type_core::ptr_is_present(_shutdown.is_null()) {
            *_shutdown = None;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_get_storage(
    mut heap: *mut zend_mm_heap,
) -> *mut zend_mm_storage {
    return (*heap).storage;
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_startup() -> *mut zend_mm_heap {
    return zend_mm_init();
}
#[no_mangle]
pub unsafe extern "C" fn zend_mm_startup_ex(
    mut handlers: *const zend_mm_handlers,
    mut data: *mut ::core::ffi::c_void,
    mut data_size: size_t,
) -> *mut zend_mm_heap {
    let mut storage: *mut zend_mm_storage = ::core::ptr::null_mut::<zend_mm_storage>();
    let mut tmp_storage: zend_mm_storage = _zend_mm_storage {
        handlers: *handlers,
        data: data,
    };
    let mut chunk: *mut zend_mm_chunk = ::core::ptr::null_mut::<zend_mm_chunk>();
    let mut heap: *mut zend_mm_heap = ::core::ptr::null_mut::<zend_mm_heap>();
    chunk = (*handlers)
        .chunk_alloc
        .expect(
            "non-null function pointer",
        )(&raw mut tmp_storage, ZEND_MM_CHUNK_SIZE, ZEND_MM_CHUNK_SIZE)
        as *mut zend_mm_chunk;
    if crate::zend_type_core::ptr_is_absent(chunk.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        fprintf(
            stderr,
            b"Can't initialize heap\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_mm_heap>();
    }
    heap = &raw mut (*chunk).heap_slot;
    (*chunk).heap = heap;
    (*chunk).next = chunk;
    (*chunk).prev = chunk;
    (*chunk).free_pages = ZEND_MM_PAGES.wrapping_sub(ZEND_MM_FIRST_PAGE as size_t)
        as uint32_t;
    (*chunk).free_tail = ZEND_MM_FIRST_PAGE as uint32_t;
    (*chunk).num = 0 as uint32_t;
    (*chunk).free_map[0 as ::core::ffi::c_int as usize] = (((1 as ::core::ffi::c_long)
        << ZEND_MM_FIRST_PAGE) - 1 as ::core::ffi::c_long) as zend_mm_bitset;
    (*chunk).map[0 as ::core::ffi::c_int as usize] = (ZEND_MM_IS_LRUN
        | (1 as ::core::ffi::c_int) << ZEND_MM_LRUN_PAGES_OFFSET) as zend_mm_page_info;
    (*heap).main_chunk = chunk;
    (*heap).cached_chunks = ::core::ptr::null_mut::<zend_mm_chunk>();
    (*heap).chunks_count = 1 as ::core::ffi::c_int;
    (*heap).peak_chunks_count = 1 as ::core::ffi::c_int;
    (*heap).cached_chunks_count = 0 as ::core::ffi::c_int;
    (*heap).avg_chunks_count = 1.0f64;
    (*heap).last_chunks_delete_boundary = 0 as ::core::ffi::c_int;
    (*heap).last_chunks_delete_count = 0 as ::core::ffi::c_int;
    (*heap).real_size = ZEND_MM_CHUNK_SIZE;
    (*heap).real_peak = ZEND_MM_CHUNK_SIZE;
    (*heap).size = 0 as size_t;
    (*heap).peak = 0 as size_t;
    zend_mm_init_key(heap);
    (*heap).limit = ZEND_MM_LIMIT_MAX;
    (*heap).overflow = 0 as ::core::ffi::c_int;
    (*heap).fallible = false_0 != 0;
    (*heap).use_custom_heap = 0 as ::core::ffi::c_int;
    (*heap).storage = &raw mut tmp_storage;
    (*heap).huge_list = ::core::ptr::null_mut::<zend_mm_huge_list>();
    memset(
        &raw mut (*heap).free_slot as *mut *mut zend_mm_free_slot
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut zend_mm_free_slot; 30]>() as size_t,
    );
    storage = _zend_mm_alloc(
        heap,
        (::core::mem::size_of::<zend_mm_storage>() as size_t).wrapping_add(data_size),
    ) as *mut zend_mm_storage;
    if crate::zend_type_core::ptr_is_absent(storage.is_null()) {
        (*handlers)
            .chunk_free
            .expect(
                "non-null function pointer",
            )(
            &raw mut tmp_storage,
            chunk as *mut ::core::ffi::c_void,
            ZEND_MM_CHUNK_SIZE,
        );
        fprintf(
            stderr,
            b"Can't initialize heap\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_mm_heap>();
    }
    memcpy(
        storage as *mut ::core::ffi::c_void,
        &raw mut tmp_storage as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_mm_storage>() as size_t,
    );
    if crate::zend_type_core::ptr_is_present(data.is_null()) {
        (*storage).data = (storage as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_mm_storage>() as usize as isize)
            as *mut ::core::ffi::c_void;
        memcpy((*storage).data, data, data_size);
    }
    (*heap).storage = storage;
    return heap;
}
#[no_mangle]
pub unsafe extern "C" fn zend_handle_delayed_oom() {
    let mut info: *mut zend_oom_info = &raw mut executor_globals.delayed_oom;
    let mut execute_data: *mut zend_execute_data = executor_globals.current_execute_data
        as *mut zend_execute_data;
    if (*info).state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_PENDING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    (*info).state = ZEND_OOM_STATE_HANDLING;
    (*alloc_globals.mm_heap).overflow = 1 as ::core::ffi::c_int;
    let mut message: *mut zend_string = zend_string_init(
        &raw mut (*(*info).message).val as *mut ::core::ffi::c_char,
        (*(*info).message).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_string_release((*info).message);
    (*info).message = message as *mut zend_string;
    if crate::zend_type_core::ptr_is_present(execute_data.is_null()) {
        executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
        zend_throw_unwind_exit();
    }
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        zend_error_zstr_at(
            E_ERROR,
            (*info).filename as *mut zend_string,
            (*info).lineno,
            (*info).message as *mut zend_string,
        );
    } else {
        executor_globals.bailout = __orig_bailout;
    }
    executor_globals.bailout = __orig_bailout;
    (*alloc_globals.mm_heap).overflow = 0 as ::core::ffi::c_int;
    executor_globals.current_execute_data = execute_data as *mut _zend_execute_data;
    zend_mm_oom_info_dtor(info);
    (*info).state = ZEND_OOM_STATE_HANDLED;
    if crate::zend_type_core::ptr_is_absent(execute_data.is_null()) {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/Zend/zend_alloc.c\0" as *const u8
                as *const ::core::ffi::c_char,
            3940 as uint32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn __zend_malloc(mut len: size_t) -> *mut ::core::ffi::c_void {
    let mut tmp: *mut ::core::ffi::c_void = malloc(len);
    if (crate::zend_type_core::ptr_is_present(tmp.is_null()) || crate::zend_type_core::value_is_zero(len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return tmp;
    }
    zend_out_of_memory();
}
#[no_mangle]
pub unsafe extern "C" fn __zend_calloc(
    mut nmemb: size_t,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut actual_size: size_t = 0;
    let mut __nmemb: size_t = nmemb;
    let mut __size: size_t = len;
    let mut __offset: size_t = 0 as size_t;
    let mut overflow: bool = false;
    actual_size = zend_safe_address(__nmemb, __size, __offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        // Round 19: explicit integer args (see zend_mm_delayed_error).
        let overflow_args: [u64; 3] = [__nmemb as u64, __size as u64, __offset as u64];
        zend_mm_delayed_error_or_panic(
            (*alloc_globals.mm_heap).fallible,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            overflow_args[0] as size_t,
            overflow_args[1] as size_t,
            overflow_args[2] as size_t,
        );
        return NULL_0;
    }
    tmp = __zend_malloc(actual_size);
    memset(tmp, 0 as ::core::ffi::c_int, actual_size);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn __zend_realloc(
    mut p: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    p = realloc(p, len);
    if (crate::zend_type_core::ptr_is_present(p.is_null()) || crate::zend_type_core::value_is_zero(len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    zend_out_of_memory();
}
#[no_mangle]
pub unsafe extern "C" fn __zend_free(mut p: *mut ::core::ffi::c_void) {
    free(p);
}
#[no_mangle]
pub unsafe extern "C" fn __zend_strdup(
    mut s: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = strdup(s);
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return tmp;
    }
    zend_out_of_memory();
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const ZEND_MM_CUSTOM_HEAP_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CUSTOM_HEAP_STD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_ulong_ntz(mut num: zend_ulong) -> ::core::ffi::c_int {
    return num.trailing_zeros() as i32;
}
pub const PR_SET_VMA: ::core::ffi::c_int = 0x53564d41 as ::core::ffi::c_int;
pub const PR_SET_VMA_ANON_NAME: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_mmap_set_name(
    mut start: *const ::core::ffi::c_void,
    mut len: size_t,
    mut name: *const ::core::ffi::c_char,
) {
    prctl(
        PR_SET_VMA,
        PR_SET_VMA_ANON_NAME,
        start as ::core::ffi::c_ulong,
        len,
        name as ::core::ffi::c_ulong,
    );
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const ZEND_MM_ALIGNMENT_LOG2: size_t = 3 as ::core::ffi::c_int as size_t;
pub const MAP_FAILED: *mut ::core::ffi::c_void = -(1 as ::core::ffi::c_int)
    as *mut ::core::ffi::c_void;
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
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_PAGES: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_div(ZEND_MM_PAGE_SIZE as size_t);
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_SMALL_SIZE: ::core::ffi::c_int = 3072 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAP_HUGETLB: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_PRIVATE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAP_ANON: ::core::ffi::c_int = MAP_ANONYMOUS;
pub const MADV_HUGEPAGE: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const __ATOMIC_SEQ_CST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
