extern "C" {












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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn __msan_unpoison(a: *const ::core::ffi::c_void, size: size_t);
    static std_object_handlers: zend_object_handlers;
    fn zend_function_dtor(zv: *mut zval);
    fn destroy_zend_class(zv: *mut zval);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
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
    fn zend_map_ptr_new() -> *mut ::core::ffi::c_void;
    fn zend_map_ptr_extend(last: size_t);
    fn zend_alloc_ce_cache(type_name: *mut zend_string);
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(__fd: ::core::ffi::c_int, __buf: *mut ::core::ffi::c_void, __nbytes: size_t)
        -> ssize_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_hooked_object_get_iterator(
        ce: *mut zend_class_entry,
        object: *mut zval,
        by_ref: ::core::ffi::c_int,
    ) -> *mut zend_object_iterator;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn siglongjmp(__env: *mut __jmp_buf_tag, __val: ::core::ffi::c_int) -> !;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_serialize_opcode_handler(op: *mut zend_op);
    fn zend_deserialize_opcode_handler(op: *mut zend_op);
    static mut zend_system_id: [::core::ffi::c_char; 32];
    static mut zend_enum_object_handlers: zend_object_handlers;
    fn zend_accel_hash_update(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
        indirect: bool,
        data: *mut ::core::ffi::c_void,
    ) -> *mut zend_accel_hash_entry;
    fn zend_accel_hash_find_entry(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
    ) -> *mut zend_accel_hash_entry;
    fn zend_accel_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut file_cache_only: bool;
    static mut accel_shared_globals: *mut zend_accel_shared_globals;
    static mut accel_globals: zend_accel_globals;
    fn zend_accel_schedule_restart_if_necessary(reason: zend_accel_restart_reason);
    fn zend_get_file_handle_timestamp(
        file_handle: *mut zend_file_handle,
        size: *mut size_t,
    ) -> accel_time_t;
    fn accelerator_shm_read_lock() -> zend_result;
    fn accel_new_interned_string(str: *mut zend_string) -> *mut zend_string;
    fn zend_accel_get_class_name_map_ptr(type_name: *mut zend_string);
    fn zend_accel_pending_ce_cache_begin();
    fn zend_accel_pending_ce_cache_commit();
    fn zend_accel_pending_ce_cache_discard();
    static mut smm_shared_globals: *mut zend_smm_shared_globals;
    fn zend_shared_alloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_shared_alloc_lock();
    fn zend_shared_alloc_unlock();
    fn zend_shared_alloc_init_xlat_table();
    fn zend_shared_alloc_destroy_xlat_table();
    fn zend_shared_alloc_register_xlat_entry(
        key: *const ::core::ffi::c_void,
        value: *const ::core::ffi::c_void,
    );
    fn zend_shared_alloc_get_xlat_entry(
        key: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn zend_adler32(
        checksum: ::core::ffi::c_uint,
        buf: *mut ::core::ffi::c_uchar,
        len: uint32_t,
    ) -> ::core::ffi::c_uint;
    static mut jit_globals: zend_jit_globals;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn writev(
        __fd: ::core::ffi::c_int,
        __iovec: *const iovec,
        __count: ::core::ffi::c_int,
    ) -> ssize_t;
    fn flock(__fd: ::core::ffi::c_int, __operation: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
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
pub struct _zend_ast_list {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub children: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast_list = _zend_ast_list;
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
pub struct _zend_ast_op_array {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub op_array: *mut zend_op_array,
}
pub type zend_ast_op_array = _zend_ast_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_fcc {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub fptr__ptr: *mut zend_function,
}
pub type zend_ast_fcc = _zend_ast_fcc;
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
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
pub type zend_attribute = _zend_attribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iovec {
    pub iov_base: *mut ::core::ffi::c_void,
    pub iov_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash_entry {
    pub hash_value: zend_ulong,
    pub key: *mut zend_string,
    pub next: *mut zend_accel_hash_entry,
    /* Tagged pointer: bit 0 (ZEND_ACCEL_HASH_INDIRECT) selects an
     * indirect entry; otherwise a script. Published/consumed with
     * atomic release/acquire (zend_accelerator_hash.h, gh24319). */
    pub data: uintptr_t,
}
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash {
    /* Bucket heads are untagged entry addresses. */
    pub hash_table: *mut uintptr_t,
    pub hash_entries: *mut zend_accel_hash_entry,
    pub num_entries: uint32_t,
    pub max_num_entries: uint32_t,
    pub num_direct_entries: uint32_t,
}
pub type zend_accel_hash = _zend_accel_hash;
// zend_accelerator_hash.h (gh24319): entry.data is a tagged
// uintptr_t; bit 0 set means indirect (points at another entry,
// tag cleared), clear means a direct script pointer. Readers do
// not take the writer lock, so the pointer and its kind are
// published together with atomic release/acquire on the slot.
// Slots are 8-byte aligned (hash_table from zend_shared_alloc;
// entry is 32 bytes with data at offset 24), as AtomicUsize
// requires. Static-inline helpers are copied per translation
// unit, as upstream.
pub const ZEND_ACCEL_HASH_INDIRECT: uintptr_t = 1;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_uintptr(
    mut ptr: *const uintptr_t,
) -> uintptr_t {
    return ::core::sync::atomic::AtomicUsize::from_ptr(ptr as *mut usize)
        .load(::core::sync::atomic::Ordering::Acquire);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_load_data(
    mut entry: *const zend_accel_hash_entry,
) -> uintptr_t {
    return zend_atomic_load_acquire_uintptr(&raw const (*entry).data);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_indirect_target(
    mut data: uintptr_t,
) -> *mut zend_accel_hash_entry {
    debug_assert!(php_zend_type_core::flags_any_set(data, ZEND_ACCEL_HASH_INDIRECT));
    return (data & !ZEND_ACCEL_HASH_INDIRECT) as *mut zend_accel_hash_entry;
}
/* An entry returned by find_entry() can become indirect before
 * the caller uses it. Resolve each atomically loaded value,
 * including newly formed chains. */
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_entry_data(
    mut entry: *const zend_accel_hash_entry,
) -> *mut ::core::ffi::c_void {
    loop {
        let data: uintptr_t = zend_accel_hash_load_data(entry);
        if php_zend_type_core::flags_are_clear(data, ZEND_ACCEL_HASH_INDIRECT) {
            return data as *mut ::core::ffi::c_void;
        }
        entry = zend_accel_hash_indirect_target(data);
    }
}
pub type accel_time_t = time_t;
pub type _zend_accel_restart_reason = ::core::ffi::c_uint;
pub const ACCEL_RESTART_USER: _zend_accel_restart_reason = 2;
pub const ACCEL_RESTART_HASH: _zend_accel_restart_reason = 1;
pub const ACCEL_RESTART_OOM: _zend_accel_restart_reason = 0;
pub type zend_accel_restart_reason = _zend_accel_restart_reason;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_early_binding {
    pub lcname: *mut zend_string,
    pub rtd_key: *mut zend_string,
    pub lc_parent_name: *mut zend_string,
    pub cache_slot: uint32_t,
}
pub type zend_early_binding = _zend_early_binding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_persistent_script {
    pub script: zend_script,
    pub compiler_halt_offset: zend_long,
    pub ping_auto_globals_mask: ::core::ffi::c_int,
    pub timestamp: accel_time_t,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: uint32_t,
    pub num_early_bindings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub early_bindings: *mut zend_early_binding,
    pub mem: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub dynamic_members: zend_persistent_script_dynamic_members,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_persistent_script_dynamic_members {
    pub last_used: time_t,
    pub hits: zend_ulong,
    pub memory_consumption: ::core::ffi::c_uint,
    pub revalidate: time_t,
}
pub type zend_persistent_script = _zend_persistent_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_directives {
    pub memory_consumption: zend_long,
    pub max_accelerated_files: zend_long,
    pub max_wasted_percentage: ::core::ffi::c_double,
    pub user_blacklist_filename: *mut ::core::ffi::c_char,
    pub force_restart_timeout: zend_long,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: zend_ulong,
    pub file_update_protection: zend_ulong,
    pub error_log: *mut ::core::ffi::c_char,
    pub memory_model: *mut ::core::ffi::c_char,
    pub log_verbosity_level: zend_long,
    pub optimization_level: zend_long,
    pub opt_debug_level: zend_long,
    pub max_file_size: zend_long,
    pub interned_strings_buffer: zend_long,
    pub restrict_api: *mut ::core::ffi::c_char,
    pub lockfile_path: *mut ::core::ffi::c_char,
    pub file_cache: *mut ::core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut ::core::ffi::c_char,
    pub preload_user: *mut ::core::ffi::c_char,
}
pub type zend_accel_directives = _zend_accel_directives;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_globals {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: zend_accel_directives,
    pub cwd: *mut zend_string,
    pub include_path: *mut zend_string,
    pub include_path_key: [::core::ffi::c_char; 32],
    pub cwd_key: [::core::ffi::c_char; 32],
    pub include_path_key_len: ::core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: ::core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: ::core::ffi::c_int,
    pub request_time: time_t,
    pub last_restart_time: time_t,
    pub xlat_table: HashTable,
    pub root_hash: zend_ulong,
    pub preloaded_internal_run_time_cache: *mut ::core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: size_t,
    pub preloading: bool,
    pub mem: *mut ::core::ffi::c_void,
    pub current_persistent_script: *mut zend_persistent_script,
    pub cache_opline: *const zend_op,
    pub cache_persistent_script: *mut zend_persistent_script,
    pub key: *mut zend_string,
    pub pending_ce_cache: *mut HashTable,
}
pub type zend_accel_globals = _zend_accel_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string_table {
    pub nTableMask: uint32_t,
    pub nNumOfElements: uint32_t,
    pub start: *mut zend_string,
    pub top: *mut zend_string,
    pub end: *mut zend_string,
    pub saved_top: *mut zend_string,
}
pub type zend_string_table = _zend_string_table;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_shared_globals {
    pub hits: zend_ulong,
    pub misses: zend_ulong,
    pub blacklist_misses: zend_ulong,
    pub oom_restarts: zend_ulong,
    pub hash_restarts: zend_ulong,
    pub manual_restarts: zend_ulong,
    pub hash: zend_accel_hash,
    pub map_ptr_last: size_t,
    pub map_ptr_static_last: size_t,
    pub start_time: time_t,
    pub last_restart_time: time_t,
    pub force_restart_time: time_t,
    pub accelerator_enabled: bool,
    pub restart_pending: bool,
    pub restart_reason: zend_accel_restart_reason,
    pub cache_status_before_restart: bool,
    pub restart_in_progress: bool,
    pub jit_counters_stopped: bool,
    pub preload_script: *mut zend_persistent_script,
    pub saved_scripts: *mut *mut zend_persistent_script,
    pub uninitialized_bucket: [uint32_t; 2],
    pub jit_dirty_func_infos: *mut ::core::ffi::c_void,
    pub jit_traces: *mut ::core::ffi::c_void,
    pub jit_exit_groups: *mut *const ::core::ffi::c_void,
    pub interned_strings: zend_string_table,
}
pub type zend_accel_shared_globals = _zend_accel_shared_globals;
pub type zend_file_cache_metainfo = _zend_file_cache_metainfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_cache_metainfo {
    pub magic: [::core::ffi::c_char; 8],
    pub system_id: [::core::ffi::c_char; 32],
    pub mem_size: size_t,
    pub str_size: size_t,
    pub script_offset: size_t,
    pub timestamp: accel_time_t,
    pub checksum: uint32_t,
}
pub type serialize_callback_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zend_persistent_script,
        *mut zend_file_cache_metainfo,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_jit_globals = _zend_jit_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_jit_globals {
    pub enabled: bool,
    pub on: bool,
    pub trigger: uint8_t,
    pub opt_level: uint8_t,
    pub opt_flags: uint32_t,
    pub options: *const ::core::ffi::c_char,
    pub buffer_size: zend_long,
    pub debug: zend_long,
    pub bisect_limit: zend_long,
    pub prof_threshold: ::core::ffi::c_double,
    pub max_root_traces: zend_long,
    pub max_side_traces: zend_long,
    pub max_exit_counters: zend_long,
    pub hot_loop: zend_long,
    pub hot_func: zend_long,
    pub hot_return: zend_long,
    pub hot_side_exit: zend_long,
    pub blacklist_root_trace: zend_long,
    pub blacklist_side_trace: zend_long,
    pub max_loop_unrolls: zend_long,
    pub max_recursive_calls: zend_long,
    pub max_recursive_returns: zend_long,
    pub max_polymorphic_calls: zend_long,
    pub max_trace_length: zend_long,
    pub symbols: *mut zend_sym_node,
    pub tracing: bool,
    pub current_trace: *mut zend_jit_trace_rec,
    pub current_frame: *mut zend_jit_trace_stack_frame,
    pub bad_root_cache_opline: [*const zend_op; 64],
    pub bad_root_cache_count: [uint8_t; 64],
    pub bad_root_cache_stop: [uint8_t; 64],
    pub bad_root_slot: uint32_t,
    pub exit_counters: *mut uint8_t,
}
pub type zend_jit_trace_stack_frame = _zend_jit_trace_stack_frame;
pub type zend_jit_trace_rec = _zend_jit_trace_rec;
pub type zend_sym_node = _sym_node;
pub type unserialize_callback_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zend_persistent_script, *mut ::core::ffi::c_void) -> (),
>;
pub type zend_smm_shared_globals = _zend_smm_shared_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_smm_shared_globals {
    pub shared_segments: *mut *mut zend_shared_segment,
    pub shared_segments_count: ::core::ffi::c_int,
    pub shared_free: size_t,
    pub wasted_shared_memory: size_t,
    pub memory_exhausted: bool,
    pub shared_memory_state: zend_shared_memory_state,
    pub app_shared_globals: *mut ::core::ffi::c_void,
    pub reserved: *mut ::core::ffi::c_void,
    pub reserved_size: size_t,
}
pub type zend_shared_memory_state = _zend_shared_memory_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_memory_state {
    pub positions: *mut size_t,
    pub shared_free: size_t,
}
pub type zend_shared_segment = _zend_shared_segment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11;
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
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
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
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_FILE_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_AST_SPECIAL_SHIFT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_AST_IS_LIST_SHIFT: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_AST_NUM_CHILDREN_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_is_special(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_SPECIAL_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_decl(mut ast: *const zend_ast) -> bool {
    return php_zend_type_core::value_is_nonzero(zend_ast_is_special(ast) as ::core::ffi::c_int)
        && (*ast).kind as ::core::ffi::c_int >= ZEND_AST_FUNC_DECL as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_list(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_IS_LIST_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_list(mut ast: *mut zend_ast) -> *mut zend_ast_list {
    return ast as *mut zend_ast_list;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_op_array(mut ast: *mut zend_ast) -> *mut zend_ast_op_array {
    return ast as *mut zend_ast_op_array;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_num_children(mut ast: *const zend_ast) -> uint32_t {
    return ((*ast).kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
}
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_DECLARE_ATTRIBUTED_CONST: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const _ZSTR_HEADER_SIZE: ::core::ffi::c_ulong = 24 as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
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
            as ::core::ffi::c_long
            != 0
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
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn zend_accel_hash_is_full(mut accel_hash: *mut zend_accel_hash) -> bool {
    if (*accel_hash).num_entries == (*accel_hash).max_num_entries {
        return 1 as ::core::ffi::c_int != 0;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    };
}
pub const ACCEL_LOG_WARNING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ACCEL_LOG_INFO: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ACCEL_LOG_DEBUG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const O_BINARY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SUFFIX: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b".bin\0") };
pub const HOOKED_ITERATOR_PLACEHOLDER: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
static mut uninitialized_bucket: [uint32_t; 2] = [HT_INVALID_IDX, HT_INVALID_IDX];
unsafe extern "C" fn zend_file_cache_mkdir(
    mut filename: *mut ::core::ffi::c_char,
    mut start: size_t,
) -> ::core::ffi::c_int {
    let mut s: *mut ::core::ffi::c_char = filename.offset(start as isize);
    while *s != 0 {
        if *s as ::core::ffi::c_int == '/' as i32 {
            let mut old: ::core::ffi::c_char = *s;
            *s = '\0' as i32 as ::core::ffi::c_char;
            if mkdir(filename, S_IRWXU as __mode_t) < 0 as ::core::ffi::c_int
                && *__errno_location() != EEXIST
            {
                *s = old;
                return FAILURE as ::core::ffi::c_int;
            }
            *s = old;
        }
        s = s.offset(1);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_file_cache_serialize_interned(
    mut str: *mut zend_string,
    mut info: *mut zend_file_cache_metainfo,
) -> *mut ::core::ffi::c_void {
    let mut len: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    ret = zend_shared_alloc_get_xlat_entry(str as *const ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    len = (24 as size_t)
        .wrapping_add((*str).len)
        .wrapping_add(1 as size_t)
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    ret = ((*info).str_size | 1 as size_t) as *mut ::core::ffi::c_void;
    zend_shared_alloc_register_xlat_entry(str as *const ::core::ffi::c_void, ret);
    let mut s: *mut zend_string = accel_globals.mem as *mut zend_string;
    if (*info).str_size.wrapping_add(len) > (*s).len {
        let mut new_len: size_t = (*info).str_size.wrapping_add(len);
        s = zend_string_realloc(
            s as *mut zend_string,
            ((_ZSTR_HEADER_SIZE as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_add(new_len)
                .wrapping_add(4095 as size_t)
                & !(0xfff as ::core::ffi::c_int) as size_t)
                .wrapping_sub((_ZSTR_HEADER_SIZE as size_t).wrapping_add(1 as size_t)),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        accel_globals.mem = s as *mut ::core::ffi::c_void;
    }
    let mut new_str: *mut zend_string = (&raw mut (*s).val as *mut ::core::ffi::c_char)
        .offset((*info).str_size as isize)
        as *mut zend_string;
    memcpy(
        new_str as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*new_str).gc.u.type_info |=
        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    (*new_str).gc.u.type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
        << GC_FLAGS_SHIFT) as uint32_t;
    (*info).str_size = (*info).str_size.wrapping_add(len);
    return ret;
}
unsafe extern "C" fn zend_file_cache_unserialize_interned(
    mut str: *mut zend_string,
    mut in_shm: bool,
) -> *mut ::core::ffi::c_void {
    str = (accel_globals.mem as *mut ::core::ffi::c_char)
        .offset((str as size_t & !(1 as size_t)) as isize) as *mut zend_string;
    if !in_shm {
        return str as *mut ::core::ffi::c_void;
    }
    let mut ret: *mut zend_string = accel_new_interned_string(str);
    if ret == str {
        let mut size: size_t = (_ZSTR_HEADER_SIZE as size_t)
            .wrapping_add((*str).len)
            .wrapping_add(1 as size_t);
        ret = zend_shared_alloc(size) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(ret.is_null()) {
            zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_OOM);
            siglongjmp(
                &raw mut *executor_globals.bailout as *mut __jmp_buf_tag,
                FAILURE as ::core::ffi::c_int,
            );
        }
        memcpy(
            ret as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            size,
        );
        zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
        (*ret).gc.u.type_info = (GC_STRING
            | (IS_STR_INTERNED | IS_STR_PERSISTENT | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
            as uint32_t;
    }
    return ret as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn zend_file_cache_serialize_hash(
    mut ht: *mut HashTable,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
    mut func: serialize_callback_t,
) {
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        (*ht).c2rust_unnamed.arData = ::core::ptr::null_mut::<Bucket>();
        return;
    }
    if (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char
        <= (*script).size as *mut ::core::ffi::c_char
    {
        return;
    }
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*ht).c2rust_unnamed.arPacked.is_null()) {
            (*ht).c2rust_unnamed.arPacked =
                ((*ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void as *mut zval;
        }
        p = (*ht).c2rust_unnamed.arPacked as *mut zval;
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            p = (buf as *mut ::core::ffi::c_char).offset(p as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        end = p.offset((*ht).nNumUsed as isize);
        while p < end {
            if zval_get_type(p) as ::core::ffi::c_int != IS_UNDEF {
                func.expect("non-null function pointer")(p, script, info, buf);
            }
            p = p.offset(1);
        }
    } else {
        let mut p_0: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        let mut end_0: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        if php_zend_type_core::ptr_is_present((*ht).c2rust_unnamed.arData.is_null()) {
            (*ht).c2rust_unnamed.arData = ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut Bucket;
        }
        p_0 = (*ht).c2rust_unnamed.arData;
        if php_zend_type_core::ptr_is_present(p_0.is_null()) {
            p_0 = (buf as *mut ::core::ffi::c_char).offset(p_0 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut Bucket;
        }
        end_0 = p_0.offset((*ht).nNumUsed as isize);
        while p_0 < end_0 {
            if zval_get_type(&raw mut (*p_0).val) as ::core::ffi::c_int != IS_UNDEF {
                if php_zend_type_core::ptr_is_present((*p_0).key.is_null()) {
                    if (*p_0).key as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*p_0).key as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        (*p_0).key = zend_file_cache_serialize_interned(
                            (*p_0).key as *mut zend_string,
                            info,
                        ) as *mut zend_string;
                    } else {
                        (*p_0).key = ((*p_0).key as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
                func.expect("non-null function pointer")(&raw mut (*p_0).val, script, info, buf);
            }
            p_0 = p_0.offset(1);
        }
    };
}
unsafe extern "C" fn zend_file_cache_serialize_ast(
    mut ast: *mut zend_ast,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut i: uint32_t = 0;
    let mut tmp: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int
    {
        zend_file_cache_serialize_zval(
            &raw mut (*(ast as *mut zend_ast_zval)).val,
            script,
            info,
            buf,
        );
    } else if zend_ast_is_list(ast) {
        let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)).is_null()
                && !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                    as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                if !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                    let ref mut fresh10 =
                        *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize);
                    *fresh10 = (*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                tmp = *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize);
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    tmp = (buf as *mut ::core::ffi::c_char).offset(tmp as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                zend_file_cache_serialize_ast(tmp, script, info, buf);
            }
            i = i.wrapping_add(1);
        }
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        let mut z: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        z.value.ptr = (*zend_ast_get_op_array(ast)).op_array as *mut ::core::ffi::c_void;
        z.u1.type_info = IS_PTR as uint32_t;
        zend_file_cache_serialize_func(&raw mut z, script, info, buf);
        let ref mut fresh11 = (*zend_ast_get_op_array(ast)).op_array;
        *fresh11 = z.value.ptr as *mut zend_op_array;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        let mut fcc: *mut zend_ast_fcc = ast as *mut zend_ast_fcc;
        (*fcc).fptr__ptr = ::core::ptr::null_mut::<zend_function>();
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        i = 0 as uint32_t;
        while i < children {
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null()
                && !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                    as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                    let ref mut fresh12 =
                        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize);
                    *fresh12 = (*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                tmp = *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize);
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    tmp = (buf as *mut ::core::ffi::c_char).offset(tmp as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                zend_file_cache_serialize_ast(tmp, script, info, buf);
            }
            i = i.wrapping_add(1);
        }
    };
}
unsafe extern "C" fn zend_file_cache_serialize_zval(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING => {
            if !((*zv).value.str_0 as *mut ::core::ffi::c_char
                <= (*script).size as *mut ::core::ffi::c_char)
            {
                if php_zend_type_core::ptr_is_present((*zv).value.str_0.is_null()) {
                    if (*zv).value.str_0 as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*zv).value.str_0 as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        (*zv).value.str_0 = zend_file_cache_serialize_interned(
                            (*zv).value.str_0 as *mut zend_string,
                            info,
                        ) as *mut zend_string;
                    } else {
                        (*zv).value.str_0 = ((*zv).value.str_0 as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
            }
        }
        IS_ARRAY => {
            if !((*zv).value.arr as *mut ::core::ffi::c_char
                <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*zv).value.arr.is_null()) {
                    (*zv).value.arr = ((*zv).value.arr as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_array;
                }
                ht = (*zv).value.arr as *mut HashTable;
                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                    ht = (buf as *mut ::core::ffi::c_char).offset(ht as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut HashTable;
                }
                zend_file_cache_serialize_hash(
                    ht,
                    script,
                    info,
                    buf,
                    Some(
                        zend_file_cache_serialize_zval
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut zend_file_cache_metainfo,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                );
            }
        }
        IS_CONSTANT_AST => {
            if !((*zv).value.ast as *mut ::core::ffi::c_char
                <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ast: *mut zend_ast_ref = ::core::ptr::null_mut::<zend_ast_ref>();
                if php_zend_type_core::ptr_is_present((*zv).value.ast.is_null()) {
                    (*zv).value.ast = ((*zv).value.ast as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_ast_ref;
                }
                ast = (*zv).value.ast;
                if php_zend_type_core::ptr_is_present(ast.is_null()) {
                    ast = (buf as *mut ::core::ffi::c_char).offset(ast as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut zend_ast_ref;
                }
                zend_file_cache_serialize_ast(
                    (ast as *mut ::core::ffi::c_char)
                        .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                        as *mut zend_ast,
                    script,
                    info,
                    buf,
                );
            }
        }
        IS_INDIRECT => {
            if php_zend_type_core::ptr_is_present((*zv).value.zv.is_null()) {
                (*zv).value.zv = ((*zv).value.zv as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void as *mut zval;
            }
        }
        IS_PTR | _ => {}
    };
}
unsafe extern "C" fn zend_file_cache_serialize_attribute(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut attr: *mut zend_attribute = (*zv).value.ptr as *mut zend_attribute;
    let mut i: uint32_t = 0;
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = ((*zv).value.ptr as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void;
    }
    attr = (*zv).value.ptr as *mut zend_attribute;
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        attr = (buf as *mut ::core::ffi::c_char).offset(attr as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_attribute;
    }
    if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
        if (*attr).name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*attr).name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*attr).name =
                zend_file_cache_serialize_interned((*attr).name, info) as *mut zend_string;
        } else {
            (*attr).name = ((*attr).name as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*attr).lcname.is_null()) {
        if (*attr).lcname as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*attr).lcname as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*attr).lcname =
                zend_file_cache_serialize_interned((*attr).lcname, info) as *mut zend_string;
        } else {
            (*attr).lcname = ((*attr).lcname as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*attr).validation_error.is_null()) {
        if (*attr).validation_error as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*attr).validation_error as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*attr).validation_error =
                zend_file_cache_serialize_interned((*attr).validation_error, info)
                    as *mut zend_string;
        } else {
            (*attr).validation_error = ((*attr).validation_error as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    i = 0 as uint32_t;
    while i < (*attr).argc {
        if !(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
            .name
            .is_null()
        {
            if (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name
                as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name
                    as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
            {
                let ref mut fresh8 =
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name;
                *fresh8 = zend_file_cache_serialize_interned(
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name,
                    info,
                ) as *mut zend_string;
            } else {
                let ref mut fresh9 =
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name;
                *fresh9 = ((*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
                    .name as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_string;
            }
        }
        zend_file_cache_serialize_zval(
            &raw mut (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).value,
            script,
            info,
            buf,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_file_cache_serialize_type(
    mut type_0: *mut zend_type,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut list: *mut zend_type_list = (*type_0).ptr as *mut zend_type_list;
        if php_zend_type_core::ptr_is_present(list.is_null()) {
            list = (list as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_type_list;
        }
        (*type_0).ptr = list as *mut ::core::ffi::c_void;
        if php_zend_type_core::ptr_is_present(list.is_null()) {
            list = (buf as *mut ::core::ffi::c_char).offset(list as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_type_list;
        }
        let mut list_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
        let mut _list: *mut zend_type = &raw mut (*list).types as *mut zend_type;
        let mut _end: *const zend_type = _list.offset((*list).num_types as isize);
        while _list < _end as *mut zend_type {
            list_type = _list;
            zend_file_cache_serialize_type(list_type, script, info, buf);
            _list = _list.offset(1);
        }
    } else if (*type_0).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
        let mut type_name: *mut zend_string = (*type_0).ptr as *mut zend_string;
        if php_zend_type_core::ptr_is_present(type_name.is_null()) {
            if type_name as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && (type_name as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
            {
                type_name = zend_file_cache_serialize_interned(type_name, info) as *mut zend_string;
            } else {
                type_name = (type_name as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_string;
            }
        }
        (*type_0).ptr = type_name as *mut ::core::ffi::c_void;
    }
}
unsafe extern "C" fn zend_file_cache_serialize_op_array(
    mut op_array: *mut zend_op_array,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    (*op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
    (*op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    if (*op_array).opcodes as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
        if !zend_shared_alloc_get_xlat_entry((*op_array).opcodes as *const ::core::ffi::c_void)
            .is_null() as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            (*op_array).refcount = -(1 as ::core::ffi::c_int) as intptr_t as *mut uint32_t;
            if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
                (*op_array).static_variables =
                    ((*op_array).static_variables as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as *mut ::core::ffi::c_void
                        as *mut HashTable;
            }
            if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
                (*op_array).literals = ((*op_array).literals as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void as *mut zval;
            }
            if php_zend_type_core::ptr_is_present((*op_array).opcodes.is_null()) {
                (*op_array).opcodes = ((*op_array).opcodes as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut zend_op;
            }
            if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
                (*op_array).arg_info = ((*op_array).arg_info as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut zend_arg_info;
            }
            if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
                (*op_array).vars = ((*op_array).vars as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
                if (*op_array).function_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*op_array).function_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*op_array).function_name =
                        zend_file_cache_serialize_interned((*op_array).function_name, info)
                            as *mut zend_string;
                } else {
                    (*op_array).function_name =
                        ((*op_array).function_name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
                if (*op_array).filename as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*op_array).filename as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*op_array).filename =
                        zend_file_cache_serialize_interned((*op_array).filename, info)
                            as *mut zend_string;
                } else {
                    (*op_array).filename = ((*op_array).filename as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
                (*op_array).live_range = ((*op_array).live_range as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut zend_live_range;
            }
            if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
                (*op_array).scope = ((*op_array).scope as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut zend_class_entry;
            }
            if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
                if (*op_array).doc_comment as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*op_array).doc_comment as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*op_array).doc_comment =
                        zend_file_cache_serialize_interned((*op_array).doc_comment, info)
                            as *mut zend_string;
                } else {
                    (*op_array).doc_comment = ((*op_array).doc_comment as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null())
                && !((*op_array).attributes as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
                    (*op_array).attributes = ((*op_array).attributes as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut HashTable;
                }
                ht = (*op_array).attributes;
                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                    ht = (buf as *mut ::core::ffi::c_char).offset(ht as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut HashTable;
                }
                zend_file_cache_serialize_hash(
                    ht,
                    script,
                    info,
                    buf,
                    Some(
                        zend_file_cache_serialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut zend_file_cache_metainfo,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                );
            }
            if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
                (*op_array).try_catch_array =
                    ((*op_array).try_catch_array as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long as *mut ::core::ffi::c_void
                        as *mut zend_try_catch_element;
            }
            if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
                (*op_array).prototype = ((*op_array).prototype as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut zend_function;
            }
            if php_zend_type_core::ptr_is_present((*op_array).prop_info.is_null()) {
                (*op_array).prop_info = ((*op_array).prop_info as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *const zend_property_info;
            }
            return;
        }
        zend_shared_alloc_register_xlat_entry(
            (*op_array).opcodes as *const ::core::ffi::c_void,
            (*op_array).opcodes as *const ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
        let mut ht_0: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
            (*op_array).static_variables =
                ((*op_array).static_variables as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut HashTable;
        }
        ht_0 = (*op_array).static_variables;
        if php_zend_type_core::ptr_is_present(ht_0.is_null()) {
            ht_0 = (buf as *mut ::core::ffi::c_char).offset(ht_0 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        zend_file_cache_serialize_hash(
            ht_0,
            script,
            info,
            buf,
            Some(
                zend_file_cache_serialize_zval
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut zend_file_cache_metainfo,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
    if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
            (*op_array).literals = ((*op_array).literals as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void as *mut zval;
        }
        p = (*op_array).literals;
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            p = (buf as *mut ::core::ffi::c_char).offset(p as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        end = p.offset((*op_array).last_literal as isize);
        while p < end {
            zend_file_cache_serialize_zval(p, script, info, buf);
            p = p.offset(1);
        }
    }
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end_0: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut literals: *mut zval = (*op_array).literals;
    if php_zend_type_core::ptr_is_present(literals.is_null()) {
        literals = (buf as *mut ::core::ffi::c_char).offset(literals as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zval;
    }
    if php_zend_type_core::ptr_is_present((*op_array).opcodes.is_null()) {
        (*op_array).opcodes = ((*op_array).opcodes as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_op;
    }
    opline = (*op_array).opcodes as *mut zend_op;
    if php_zend_type_core::ptr_is_present(opline.is_null()) {
        opline = (buf as *mut ::core::ffi::c_char).offset(opline as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_op;
    }
    end_0 = opline.offset((*op_array).last as isize);
    while opline < end_0 {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_OP_DATA
            && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
                == ZEND_DECLARE_ATTRIBUTED_CONST
        {
            let mut literal: *mut zval = (opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval;
            if php_zend_type_core::ptr_is_present((*literal).value.ptr.is_null())
                && !((*literal).value.ptr as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ht_1: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*literal).value.ptr.is_null()) {
                    (*literal).value.ptr = ((*literal).value.ptr as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void;
                }
                ht_1 = (*literal).value.ptr as *mut HashTable;
                if php_zend_type_core::ptr_is_present(ht_1.is_null()) {
                    ht_1 = (buf as *mut ::core::ffi::c_char).offset(ht_1 as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut HashTable;
                }
                zend_file_cache_serialize_hash(
                    ht_1,
                    script,
                    info,
                    buf,
                    Some(
                        zend_file_cache_serialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut zend_file_cache_metainfo,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                );
            }
        }
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval)
                .offset_from(literals) as ::core::ffi::c_long
                as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((opline as *mut ::core::ffi::c_char)
                .offset((*opline).op2.constant as int32_t as isize)
                as *mut zval)
                .offset_from(literals) as ::core::ffi::c_long
                as uint32_t;
        }
        zend_serialize_opcode_handler(opline);
        opline = opline.offset(1);
    }
    if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
        let mut p_0: *mut zend_arg_info = ::core::ptr::null_mut::<zend_arg_info>();
        let mut end_1: *mut zend_arg_info = ::core::ptr::null_mut::<zend_arg_info>();
        if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
            (*op_array).arg_info = ((*op_array).arg_info as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_arg_info;
        }
        p_0 = (*op_array).arg_info;
        if php_zend_type_core::ptr_is_present(p_0.is_null()) {
            p_0 = (buf as *mut ::core::ffi::c_char).offset(p_0 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_arg_info;
        }
        end_1 = p_0.offset((*op_array).num_args as isize);
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            p_0 = p_0.offset(-1);
        }
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            end_1 = end_1.offset(1);
        }
        while p_0 < end_1 {
            if !((*p_0).name as *mut ::core::ffi::c_char
                <= (*script).size as *mut ::core::ffi::c_char)
            {
                if php_zend_type_core::ptr_is_present((*p_0).name.is_null()) {
                    if (*p_0).name as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*p_0).name as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        (*p_0).name = zend_file_cache_serialize_interned((*p_0).name, info)
                            as *mut zend_string;
                    } else {
                        (*p_0).name = ((*p_0).name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
            }
            zend_file_cache_serialize_type(&raw mut (*p_0).type_0, script, info, buf);
            p_0 = p_0.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
        let mut p_1: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
        let mut end_2: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
        if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
            (*op_array).vars = ((*op_array).vars as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut *mut zend_string;
        }
        p_1 = (*op_array).vars;
        if php_zend_type_core::ptr_is_present(p_1.is_null()) {
            p_1 = (buf as *mut ::core::ffi::c_char).offset(p_1 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_string;
        }
        end_2 = p_1.offset((*op_array).last_var as isize);
        while p_1 < end_2 {
            if !(*p_1 as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char) {
                if php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                    if *p_1 as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && (*p_1 as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        *p_1 = zend_file_cache_serialize_interned(*p_1, info) as *mut zend_string;
                    } else {
                        *p_1 = (*p_1 as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
            }
            p_1 = p_1.offset(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*op_array).num_dynamic_func_defs) {
        let mut defs: *mut *mut zend_op_array = ::core::ptr::null_mut::<*mut zend_op_array>();
        if php_zend_type_core::ptr_is_present((*op_array).dynamic_func_defs.is_null()) {
            (*op_array).dynamic_func_defs =
                ((*op_array).dynamic_func_defs as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut *mut zend_op_array;
        }
        defs = (*op_array).dynamic_func_defs;
        if php_zend_type_core::ptr_is_present(defs.is_null()) {
            defs = (buf as *mut ::core::ffi::c_char).offset(defs as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_op_array;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*op_array).num_dynamic_func_defs {
            let mut def: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
            if !(*defs.offset(i as isize)).is_null() {
                let ref mut fresh7 = *defs.offset(i as isize);
                *fresh7 = (*defs.offset(i as isize) as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_op_array;
            }
            def = *defs.offset(i as isize);
            if php_zend_type_core::ptr_is_present(def.is_null()) {
                def = (buf as *mut ::core::ffi::c_char).offset(def as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_op_array;
            }
            zend_file_cache_serialize_op_array(def, script, info, buf);
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        if (*op_array).function_name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).function_name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*op_array).function_name =
                zend_file_cache_serialize_interned((*op_array).function_name, info)
                    as *mut zend_string;
        } else {
            (*op_array).function_name = ((*op_array).function_name as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
        if (*op_array).filename as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).filename as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*op_array).filename =
                zend_file_cache_serialize_interned((*op_array).filename, info) as *mut zend_string;
        } else {
            (*op_array).filename = ((*op_array).filename as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        (*op_array).live_range = ((*op_array).live_range as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_live_range;
    }
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
        (*op_array).scope = ((*op_array).scope as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_class_entry;
    }
    if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
        if (*op_array).doc_comment as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).doc_comment as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*op_array).doc_comment =
                zend_file_cache_serialize_interned((*op_array).doc_comment, info)
                    as *mut zend_string;
        } else {
            (*op_array).doc_comment = ((*op_array).doc_comment as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null())
        && !((*op_array).attributes as *mut ::core::ffi::c_char
            <= (*script).size as *mut ::core::ffi::c_char)
    {
        let mut ht_2: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
            (*op_array).attributes = ((*op_array).attributes as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        ht_2 = (*op_array).attributes;
        if php_zend_type_core::ptr_is_present(ht_2.is_null()) {
            ht_2 = (buf as *mut ::core::ffi::c_char).offset(ht_2 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        zend_file_cache_serialize_hash(
            ht_2,
            script,
            info,
            buf,
            Some(
                zend_file_cache_serialize_attribute
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut zend_file_cache_metainfo,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
    if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
        (*op_array).try_catch_array = ((*op_array).try_catch_array as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_try_catch_element;
    }
    if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
        (*op_array).prototype = ((*op_array).prototype as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*op_array).prop_info.is_null()) {
        (*op_array).prop_info = ((*op_array).prop_info as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *const zend_property_info;
    }
}
unsafe extern "C" fn zend_file_cache_serialize_func(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = ((*zv).value.ptr as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void;
    }
    func = (*zv).value.ptr as *mut zend_function;
    if php_zend_type_core::ptr_is_present(func.is_null()) {
        func = (buf as *mut ::core::ffi::c_char).offset(func as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    zend_file_cache_serialize_op_array(&raw mut (*func).op_array, script, info, buf);
}
unsafe extern "C" fn zend_file_cache_serialize_prop_info(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    if !((*zv).value.ptr as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char)
    {
        let mut prop: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
            (*zv).value.ptr = ((*zv).value.ptr as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void;
        }
        prop = (*zv).value.ptr as *mut zend_property_info;
        if php_zend_type_core::ptr_is_present(prop.is_null()) {
            prop = (buf as *mut ::core::ffi::c_char).offset(prop as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_property_info;
        }
        if !((*prop).ce as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char) {
            if php_zend_type_core::ptr_is_present((*prop).ce.is_null()) {
                (*prop).ce = ((*prop).ce as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_class_entry;
            }
            if php_zend_type_core::ptr_is_present((*prop).name.is_null()) {
                if (*prop).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*prop).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*prop).name =
                        zend_file_cache_serialize_interned((*prop).name, info) as *mut zend_string;
                } else {
                    (*prop).name = ((*prop).name as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            if php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null()) {
                if php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null()) {
                    if (*prop).doc_comment as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*prop).doc_comment as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        (*prop).doc_comment =
                            zend_file_cache_serialize_interned((*prop).doc_comment, info)
                                as *mut zend_string;
                    } else {
                        (*prop).doc_comment = ((*prop).doc_comment as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
            }
            if php_zend_type_core::ptr_is_present((*prop).attributes.is_null())
                && !((*prop).attributes as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*prop).attributes.is_null()) {
                    (*prop).attributes = ((*prop).attributes as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut HashTable;
                }
                ht = (*prop).attributes;
                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                    ht = (buf as *mut ::core::ffi::c_char).offset(ht as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut HashTable;
                }
                zend_file_cache_serialize_hash(
                    ht,
                    script,
                    info,
                    buf,
                    Some(
                        zend_file_cache_serialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut zend_file_cache_metainfo,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                );
            }
            if php_zend_type_core::ptr_is_present((*prop).prototype.is_null()) {
                (*prop).prototype = ((*prop).prototype as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *const zend_property_info;
            }
            if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                    (*prop).hooks = ((*prop).hooks as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut *mut zend_function;
                }
                let mut hooks: *mut *mut zend_function = (*prop).hooks;
                if php_zend_type_core::ptr_is_present(hooks.is_null()) {
                    hooks = (buf as *mut ::core::ffi::c_char).offset(hooks as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut *mut zend_function;
                }
                let mut i: uint32_t = 0 as uint32_t;
                while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                    if !(*hooks.offset(i as isize)).is_null() {
                        if !(*hooks.offset(i as isize)).is_null() {
                            let ref mut fresh24 = *hooks.offset(i as isize);
                            *fresh24 = (*hooks.offset(i as isize) as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_function;
                        }
                        let mut hook: *mut zend_function = *hooks.offset(i as isize);
                        if php_zend_type_core::ptr_is_present(hook.is_null()) {
                            hook = (buf as *mut ::core::ffi::c_char).offset(hook as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_function;
                        }
                        zend_file_cache_serialize_op_array(
                            &raw mut (*hook).op_array,
                            script,
                            info,
                            buf,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            zend_file_cache_serialize_type(&raw mut (*prop).type_0, script, info, buf);
        }
    }
}
unsafe extern "C" fn zend_file_cache_serialize_class_constant(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    if !((*zv).value.ptr as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char)
    {
        let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
            (*zv).value.ptr = ((*zv).value.ptr as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void;
        }
        c = (*zv).value.ptr as *mut zend_class_constant;
        if php_zend_type_core::ptr_is_present(c.is_null()) {
            c = (buf as *mut ::core::ffi::c_char).offset(c as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_class_constant;
        }
        if !((*c).ce as *mut ::core::ffi::c_char <= (*script).size as *mut ::core::ffi::c_char) {
            if php_zend_type_core::ptr_is_present((*c).ce.is_null()) {
                (*c).ce = ((*c).ce as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_class_entry;
            }
            zend_file_cache_serialize_zval(&raw mut (*c).value, script, info, buf);
            if php_zend_type_core::ptr_is_present((*c).doc_comment.is_null()) {
                if php_zend_type_core::ptr_is_present((*c).doc_comment.is_null()) {
                    if (*c).doc_comment as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*c).doc_comment as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char
                    {
                        (*c).doc_comment =
                            zend_file_cache_serialize_interned((*c).doc_comment, info)
                                as *mut zend_string;
                    } else {
                        (*c).doc_comment = ((*c).doc_comment as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                    }
                }
            }
            if php_zend_type_core::ptr_is_present((*c).attributes.is_null())
                && !((*c).attributes as *mut ::core::ffi::c_char
                    <= (*script).size as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*c).attributes.is_null()) {
                    (*c).attributes = ((*c).attributes as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut HashTable;
                }
                ht = (*c).attributes;
                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                    ht = (buf as *mut ::core::ffi::c_char).offset(ht as size_t as isize)
                        as *mut ::core::ffi::c_void as *mut HashTable;
                }
                zend_file_cache_serialize_hash(
                    ht,
                    script,
                    info,
                    buf,
                    Some(
                        zend_file_cache_serialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut zend_file_cache_metainfo,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                );
            }
            zend_file_cache_serialize_type(&raw mut (*c).type_0, script, info, buf);
        }
    }
}
unsafe extern "C" fn zend_file_cache_serialize_class(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = ((*zv).value.ptr as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void;
    }
    ce = (*zv).value.ptr as *mut zend_class_entry;
    if php_zend_type_core::ptr_is_present(ce.is_null()) {
        ce = (buf as *mut ::core::ffi::c_char).offset(ce as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_class_entry;
    }
    if php_zend_type_core::ptr_is_present((*ce).name.is_null()) {
        if (*ce).name as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*ce).name as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*ce).name = zend_file_cache_serialize_interned((*ce).name, info) as *mut zend_string;
        } else {
            (*ce).name = ((*ce).name as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
        if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
                if (*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*ce).c2rust_unnamed.parent_name =
                        zend_file_cache_serialize_interned((*ce).c2rust_unnamed.parent_name, info)
                            as *mut zend_string;
                } else {
                    (*ce).c2rust_unnamed.parent_name =
                        ((*ce).c2rust_unnamed.parent_name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
        } else if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
            (*ce).c2rust_unnamed.parent = ((*ce).c2rust_unnamed.parent as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_class_entry;
        }
    }
    zend_file_cache_serialize_hash(
        &raw mut (*ce).function_table,
        script,
        info,
        buf,
        Some(
            zend_file_cache_serialize_func
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut zend_file_cache_metainfo,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
            (*ce).default_properties_table =
                ((*ce).default_properties_table as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void as *mut zval;
        }
        p = (*ce).default_properties_table as *mut zval;
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            p = (buf as *mut ::core::ffi::c_char).offset(p as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        end = p.offset((*ce).default_properties_count as isize);
        while p < end {
            zend_file_cache_serialize_zval(p, script, info, buf);
            p = p.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
        let mut p_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end_0: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
            (*ce).default_static_members_table =
                ((*ce).default_static_members_table as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void as *mut zval;
        }
        p_0 = (*ce).default_static_members_table as *mut zval;
        if php_zend_type_core::ptr_is_present(p_0.is_null()) {
            p_0 = (buf as *mut ::core::ffi::c_char).offset(p_0 as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        end_0 = p_0.offset((*ce).default_static_members_count as isize);
        while p_0 < end_0 {
            zend_file_cache_serialize_zval(p_0, script, info, buf);
            p_0 = p_0.offset(1);
        }
    }
    zend_file_cache_serialize_hash(
        &raw mut (*ce).constants_table,
        script,
        info,
        buf,
        Some(
            zend_file_cache_serialize_class_constant
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut zend_file_cache_metainfo,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    if php_zend_type_core::ptr_is_present((*ce).info.user.filename.is_null()) {
        if (*ce).info.user.filename as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*ce).info.user.filename as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*ce).info.user.filename =
                zend_file_cache_serialize_interned((*ce).info.user.filename, info)
                    as *mut zend_string;
        } else {
            (*ce).info.user.filename = ((*ce).info.user.filename as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).doc_comment.is_null()) {
        if (*ce).doc_comment as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*ce).doc_comment as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*ce).doc_comment =
                zend_file_cache_serialize_interned((*ce).doc_comment, info) as *mut zend_string;
        } else {
            (*ce).doc_comment = ((*ce).doc_comment as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).attributes.is_null())
        && !((*ce).attributes as *mut ::core::ffi::c_char
            <= (*script).size as *mut ::core::ffi::c_char)
    {
        let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
            (*ce).attributes = ((*ce).attributes as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut HashTable;
        }
        ht = (*ce).attributes;
        if php_zend_type_core::ptr_is_present(ht.is_null()) {
            ht = (buf as *mut ::core::ffi::c_char).offset(ht as size_t as isize)
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        zend_file_cache_serialize_hash(
            ht,
            script,
            info,
            buf,
            Some(
                zend_file_cache_serialize_attribute
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut zend_file_cache_metainfo,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
    zend_file_cache_serialize_hash(
        &raw mut (*ce).properties_info,
        script,
        info,
        buf,
        Some(
            zend_file_cache_serialize_prop_info
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut zend_file_cache_metainfo,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
        let mut i: uint32_t = 0;
        let mut table: *mut *mut zend_property_info =
            ::core::ptr::null_mut::<*mut zend_property_info>();
        if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
            (*ce).properties_info_table = ((*ce).properties_info_table as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut *mut _zend_property_info;
        }
        table = (*ce).properties_info_table as *mut *mut zend_property_info;
        if php_zend_type_core::ptr_is_present(table.is_null()) {
            table = (buf as *mut ::core::ffi::c_char).offset(table as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_property_info;
        }
        i = 0 as uint32_t;
        while i < (*ce).default_properties_count as uint32_t {
            if !(*table.offset(i as isize)).is_null() {
                let ref mut fresh13 = *table.offset(i as isize);
                *fresh13 = (*table.offset(i as isize) as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_property_info;
            }
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) {
        let mut i_0: uint32_t = 0;
        let mut interface_names: *mut zend_class_name = ::core::ptr::null_mut::<zend_class_name>();
        if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed_1.interface_names.is_null()) {
            (*ce).c2rust_unnamed_1.interface_names =
                ((*ce).c2rust_unnamed_1.interface_names as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_class_name;
        }
        interface_names = (*ce).c2rust_unnamed_1.interface_names;
        if php_zend_type_core::ptr_is_present(interface_names.is_null()) {
            interface_names = (buf as *mut ::core::ffi::c_char)
                .offset(interface_names as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_class_name;
        }
        i_0 = 0 as uint32_t;
        while i_0 < (*ce).num_interfaces {
            if !(*interface_names.offset(i_0 as isize)).name.is_null() {
                if (*interface_names.offset(i_0 as isize)).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*interface_names.offset(i_0 as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh14 = (*interface_names.offset(i_0 as isize)).name;
                    *fresh14 = zend_file_cache_serialize_interned(
                        (*interface_names.offset(i_0 as isize)).name,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh15 = (*interface_names.offset(i_0 as isize)).name;
                    *fresh15 =
                        ((*interface_names.offset(i_0 as isize)).name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            if !(*interface_names.offset(i_0 as isize)).lc_name.is_null() {
                if (*interface_names.offset(i_0 as isize)).lc_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*interface_names.offset(i_0 as isize)).lc_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh16 = (*interface_names.offset(i_0 as isize)).lc_name;
                    *fresh16 = zend_file_cache_serialize_interned(
                        (*interface_names.offset(i_0 as isize)).lc_name,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh17 = (*interface_names.offset(i_0 as isize)).lc_name;
                    *fresh17 = ((*interface_names.offset(i_0 as isize)).lc_name
                        as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_traits) {
        let mut i_1: uint32_t = 0;
        let mut trait_names: *mut zend_class_name = ::core::ptr::null_mut::<zend_class_name>();
        if php_zend_type_core::ptr_is_present((*ce).trait_names.is_null()) {
            (*ce).trait_names = ((*ce).trait_names as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut zend_class_name;
        }
        trait_names = (*ce).trait_names;
        if php_zend_type_core::ptr_is_present(trait_names.is_null()) {
            trait_names = (buf as *mut ::core::ffi::c_char).offset(trait_names as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_class_name;
        }
        i_1 = 0 as uint32_t;
        while i_1 < (*ce).num_traits {
            if !(*trait_names.offset(i_1 as isize)).name.is_null() {
                if (*trait_names.offset(i_1 as isize)).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*trait_names.offset(i_1 as isize)).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh18 = (*trait_names.offset(i_1 as isize)).name;
                    *fresh18 = zend_file_cache_serialize_interned(
                        (*trait_names.offset(i_1 as isize)).name,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh19 = (*trait_names.offset(i_1 as isize)).name;
                    *fresh19 =
                        ((*trait_names.offset(i_1 as isize)).name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            if !(*trait_names.offset(i_1 as isize)).lc_name.is_null() {
                if (*trait_names.offset(i_1 as isize)).lc_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*trait_names.offset(i_1 as isize)).lc_name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh20 = (*trait_names.offset(i_1 as isize)).lc_name;
                    *fresh20 = zend_file_cache_serialize_interned(
                        (*trait_names.offset(i_1 as isize)).lc_name,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh21 = (*trait_names.offset(i_1 as isize)).lc_name;
                    *fresh21 =
                        ((*trait_names.offset(i_1 as isize)).lc_name as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            i_1 = i_1.wrapping_add(1);
        }
        if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
            let mut p_1: *mut *mut zend_trait_alias =
                ::core::ptr::null_mut::<*mut zend_trait_alias>();
            let mut q: *mut zend_trait_alias = ::core::ptr::null_mut::<zend_trait_alias>();
            if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
                (*ce).trait_aliases = ((*ce).trait_aliases as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_trait_alias;
            }
            p_1 = (*ce).trait_aliases;
            if php_zend_type_core::ptr_is_present(p_1.is_null()) {
                p_1 = (buf as *mut ::core::ffi::c_char).offset(p_1 as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut *mut zend_trait_alias;
            }
            while php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                if php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                    *p_1 = (*p_1 as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_alias;
                }
                q = *p_1;
                if php_zend_type_core::ptr_is_present(q.is_null()) {
                    q = (buf as *mut ::core::ffi::c_char).offset(q as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_alias;
                }
                if php_zend_type_core::ptr_is_present((*q).trait_method.method_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).trait_method.method_name.is_null()) {
                        if (*q).trait_method.method_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*q).trait_method.method_name as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            (*q).trait_method.method_name = zend_file_cache_serialize_interned(
                                (*q).trait_method.method_name,
                                info,
                            )
                                as *mut zend_string;
                        } else {
                            (*q).trait_method.method_name = ((*q).trait_method.method_name
                                as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q).trait_method.class_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).trait_method.class_name.is_null()) {
                        if (*q).trait_method.class_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*q).trait_method.class_name as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            (*q).trait_method.class_name = zend_file_cache_serialize_interned(
                                (*q).trait_method.class_name,
                                info,
                            )
                                as *mut zend_string;
                        } else {
                            (*q).trait_method.class_name = ((*q).trait_method.class_name
                                as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q).alias.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).alias.is_null()) {
                        if (*q).alias as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*q).alias as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            (*q).alias = zend_file_cache_serialize_interned((*q).alias, info)
                                as *mut zend_string;
                        } else {
                            (*q).alias = ((*q).alias as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                }
                p_1 = p_1.offset(1);
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
            let mut p_2: *mut *mut zend_trait_precedence =
                ::core::ptr::null_mut::<*mut zend_trait_precedence>();
            let mut q_0: *mut zend_trait_precedence =
                ::core::ptr::null_mut::<zend_trait_precedence>();
            let mut j: uint32_t = 0;
            if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
                (*ce).trait_precedences = ((*ce).trait_precedences as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_trait_precedence;
            }
            p_2 = (*ce).trait_precedences;
            if php_zend_type_core::ptr_is_present(p_2.is_null()) {
                p_2 = (buf as *mut ::core::ffi::c_char).offset(p_2 as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_trait_precedence;
            }
            while php_zend_type_core::ptr_is_present((*p_2).is_null()) {
                if php_zend_type_core::ptr_is_present((*p_2).is_null()) {
                    *p_2 = (*p_2 as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_precedence;
                }
                q_0 = *p_2;
                if php_zend_type_core::ptr_is_present(q_0.is_null()) {
                    q_0 = (buf as *mut ::core::ffi::c_char).offset(q_0 as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_precedence;
                }
                if php_zend_type_core::ptr_is_present((*q_0).trait_method.method_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q_0).trait_method.method_name.is_null()) {
                        if (*q_0).trait_method.method_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*q_0).trait_method.method_name as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            (*q_0).trait_method.method_name = zend_file_cache_serialize_interned(
                                (*q_0).trait_method.method_name,
                                info,
                            )
                                as *mut zend_string;
                        } else {
                            (*q_0).trait_method.method_name = ((*q_0).trait_method.method_name
                                as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q_0).trait_method.class_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q_0).trait_method.class_name.is_null()) {
                        if (*q_0).trait_method.class_name as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && ((*q_0).trait_method.class_name as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            (*q_0).trait_method.class_name = zend_file_cache_serialize_interned(
                                (*q_0).trait_method.class_name,
                                info,
                            )
                                as *mut zend_string;
                        } else {
                            (*q_0).trait_method.class_name = ((*q_0).trait_method.class_name
                                as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                }
                j = 0 as uint32_t;
                while j < (*q_0).num_excludes {
                    if !(*(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                        .offset(j as isize))
                    .is_null()
                    {
                        if *(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                            .offset(j as isize)
                            as *mut ::core::ffi::c_char
                            >= (*accel_shared_globals).interned_strings.start
                                as *mut ::core::ffi::c_char
                            && (*(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char)
                                < (*accel_shared_globals).interned_strings.top
                                    as *mut ::core::ffi::c_char
                        {
                            let ref mut fresh22 = *(&raw mut (*q_0).exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize);
                            *fresh22 = zend_file_cache_serialize_interned(
                                *(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                                    .offset(j as isize),
                                info,
                            ) as *mut zend_string;
                        } else {
                            let ref mut fresh23 = *(&raw mut (*q_0).exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize);
                            *fresh23 = (*(&raw mut (*q_0).exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char)
                                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                        }
                    }
                    j = j.wrapping_add(1);
                }
                p_2 = p_2.offset(1);
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).constructor.is_null()) {
        (*ce).constructor = ((*ce).constructor as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).destructor.is_null()) {
        (*ce).destructor = ((*ce).destructor as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).clone.is_null()) {
        (*ce).clone = ((*ce).clone as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__get.is_null()) {
        (*ce).__get = ((*ce).__get as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__set.is_null()) {
        (*ce).__set = ((*ce).__set as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__call.is_null()) {
        (*ce).__call = ((*ce).__call as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__serialize.is_null()) {
        (*ce).__serialize = ((*ce).__serialize as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__unserialize.is_null()) {
        (*ce).__unserialize = ((*ce).__unserialize as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__isset.is_null()) {
        (*ce).__isset = ((*ce).__isset as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__unset.is_null()) {
        (*ce).__unset = ((*ce).__unset as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__tostring.is_null()) {
        (*ce).__tostring = ((*ce).__tostring as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__callstatic.is_null()) {
        (*ce).__callstatic = ((*ce).__callstatic as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__debugInfo.is_null()) {
        (*ce).__debugInfo = ((*ce).__debugInfo as *mut ::core::ffi::c_char)
            .offset_from((*script).mem as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as *mut ::core::ffi::c_void
            as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
        if !(*(*ce).iterator_funcs_ptr).zf_new_iterator.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_new_iterator =
                ((*(*ce).iterator_funcs_ptr).zf_new_iterator as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_rewind.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_rewind =
                ((*(*ce).iterator_funcs_ptr).zf_rewind as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_valid.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_valid =
                ((*(*ce).iterator_funcs_ptr).zf_valid as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_key.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_key =
                ((*(*ce).iterator_funcs_ptr).zf_key as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_current.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_current =
                ((*(*ce).iterator_funcs_ptr).zf_current as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_next.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_next =
                ((*(*ce).iterator_funcs_ptr).zf_next as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
            (*ce).iterator_funcs_ptr = ((*ce).iterator_funcs_ptr as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_class_iterator_funcs;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetget.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetget =
                ((*(*ce).arrayaccess_funcs_ptr).zf_offsetget as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetexists.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetexists =
                ((*(*ce).arrayaccess_funcs_ptr).zf_offsetexists as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetset.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetset =
                ((*(*ce).arrayaccess_funcs_ptr).zf_offsetset as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetunset.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetunset =
                ((*(*ce).arrayaccess_funcs_ptr).zf_offsetunset as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_function;
        }
        if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
            (*ce).arrayaccess_funcs_ptr = ((*ce).arrayaccess_funcs_ptr as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_class_arrayaccess_funcs;
        }
    }
    (*ce).static_members_table__ptr = ::core::ptr::null_mut::<zval>();
    (*ce).mutable_data__ptr = ::core::ptr::null_mut::<zend_class_mutable_data>();
    (*ce).inheritance_cache = ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
    if (*ce).get_iterator.is_some() {
        (*ce).get_iterator = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<
                unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zval,
                    ::core::ffi::c_int,
                ) -> *mut zend_object_iterator,
            >,
        >(HOOKED_ITERATOR_PLACEHOLDER);
    }
}
unsafe extern "C" fn zend_file_cache_serialize_warnings(
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present((*script).warnings.is_null()) {
        let mut warnings: *mut *mut zend_error_info =
            ::core::ptr::null_mut::<*mut zend_error_info>();
        if php_zend_type_core::ptr_is_present((*script).warnings.is_null()) {
            (*script).warnings = ((*script).warnings as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as *mut ::core::ffi::c_void
                as *mut *mut zend_error_info;
        }
        warnings = (*script).warnings;
        if php_zend_type_core::ptr_is_present(warnings.is_null()) {
            warnings = (buf as *mut ::core::ffi::c_char).offset(warnings as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_error_info;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*script).num_warnings {
            let mut warning: *mut zend_error_info = ::core::ptr::null_mut::<zend_error_info>();
            if !(*warnings.offset(i as isize)).is_null() {
                let ref mut fresh6 = *warnings.offset(i as isize);
                *fresh6 = (*warnings.offset(i as isize) as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_error_info;
            }
            warning = *warnings.offset(i as isize);
            if php_zend_type_core::ptr_is_present(warning.is_null()) {
                warning = (buf as *mut ::core::ffi::c_char).offset(warning as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_error_info;
            }
            if php_zend_type_core::ptr_is_present((*warning).filename.is_null()) {
                if (*warning).filename as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*warning).filename as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*warning).filename =
                        zend_file_cache_serialize_interned((*warning).filename, info)
                            as *mut zend_string;
                } else {
                    (*warning).filename = ((*warning).filename as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            if php_zend_type_core::ptr_is_present((*warning).message.is_null()) {
                if (*warning).message as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*warning).message as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    (*warning).message =
                        zend_file_cache_serialize_interned((*warning).message, info)
                            as *mut zend_string;
                } else {
                    (*warning).message = ((*warning).message as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_file_cache_serialize_early_bindings(
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present((*script).early_bindings.is_null()) {
        if php_zend_type_core::ptr_is_present((*script).early_bindings.is_null()) {
            (*script).early_bindings = ((*script).early_bindings as *mut ::core::ffi::c_char)
                .offset_from((*script).mem as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                as *mut ::core::ffi::c_void
                as *mut zend_early_binding;
        }
        let mut early_bindings: *mut zend_early_binding = (*script).early_bindings;
        if php_zend_type_core::ptr_is_present(early_bindings.is_null()) {
            early_bindings = (buf as *mut ::core::ffi::c_char)
                .offset(early_bindings as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_early_binding;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*script).num_early_bindings {
            if !(*early_bindings.offset(i as isize)).lcname.is_null() {
                if (*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh0 = (*early_bindings.offset(i as isize)).lcname;
                    *fresh0 = zend_file_cache_serialize_interned(
                        (*early_bindings.offset(i as isize)).lcname,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh1 = (*early_bindings.offset(i as isize)).lcname;
                    *fresh1 =
                        ((*early_bindings.offset(i as isize)).lcname as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            if !(*early_bindings.offset(i as isize)).rtd_key.is_null() {
                if (*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh2 = (*early_bindings.offset(i as isize)).rtd_key;
                    *fresh2 = zend_file_cache_serialize_interned(
                        (*early_bindings.offset(i as isize)).rtd_key,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh3 = (*early_bindings.offset(i as isize)).rtd_key;
                    *fresh3 =
                        ((*early_bindings.offset(i as isize)).rtd_key as *mut ::core::ffi::c_char)
                            .offset_from((*script).mem as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as *mut ::core::ffi::c_void as *mut zend_string;
                }
            }
            if !(*early_bindings.offset(i as isize))
                .lc_parent_name
                .is_null()
            {
                if (*early_bindings.offset(i as isize)).lc_parent_name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*early_bindings.offset(i as isize)).lc_parent_name
                        as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
                {
                    let ref mut fresh4 = (*early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh4 = zend_file_cache_serialize_interned(
                        (*early_bindings.offset(i as isize)).lc_parent_name,
                        info,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh5 = (*early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh5 = ((*early_bindings.offset(i as isize)).lc_parent_name
                        as *mut ::core::ffi::c_char)
                        .offset_from((*script).mem as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_file_cache_serialize(
    mut script: *mut zend_persistent_script,
    mut info: *mut zend_file_cache_metainfo,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut new_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    memcpy(
        &raw mut (*info).magic as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        b"OPCACHE\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        8 as size_t,
    );
    memcpy(
        &raw mut (*info).system_id as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut zend_system_id as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        32 as size_t,
    );
    (*info).mem_size = (*script).size;
    (*info).str_size = 0 as size_t;
    (*info).script_offset = (script as *mut ::core::ffi::c_char)
        .offset_from((*script).mem as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t;
    (*info).timestamp = (*script).timestamp;
    memcpy(buf, (*script).mem, (*script).size);
    new_script = (buf as *mut ::core::ffi::c_char).offset((*info).script_offset as isize)
        as *mut zend_persistent_script;
    if php_zend_type_core::ptr_is_present((*new_script).script.filename.is_null()) {
        if (*new_script).script.filename as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*new_script).script.filename as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
        {
            (*new_script).script.filename =
                zend_file_cache_serialize_interned((*new_script).script.filename, info)
                    as *mut zend_string;
        } else {
            (*new_script).script.filename =
                ((*new_script).script.filename as *mut ::core::ffi::c_char)
                    .offset_from((*script).mem as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as *mut ::core::ffi::c_void
                    as *mut zend_string;
        }
    }
    zend_file_cache_serialize_hash(
        &raw mut (*new_script).script.class_table,
        script,
        info,
        buf,
        Some(
            zend_file_cache_serialize_class
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut zend_file_cache_metainfo,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    zend_file_cache_serialize_hash(
        &raw mut (*new_script).script.function_table,
        script,
        info,
        buf,
        Some(
            zend_file_cache_serialize_func
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut zend_file_cache_metainfo,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    zend_file_cache_serialize_op_array(
        &raw mut (*new_script).script.main_op_array,
        script,
        info,
        buf,
    );
    zend_file_cache_serialize_warnings(new_script, info, buf);
    zend_file_cache_serialize_early_bindings(new_script, info, buf);
    (*new_script).mem = NULL_0;
}
unsafe extern "C" fn zend_file_cache_get_bin_file_path(
    mut script_path: *mut zend_string,
) -> *mut ::core::ffi::c_char {
    let mut len: size_t = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    len = strlen(accel_globals.accel_directives.file_cache);
    filename = (if 0 != 0 {
        if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if len
            .wrapping_add(33 as size_t)
            .wrapping_add((*script_path).len)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                len.wrapping_add(33 as size_t)
                    .wrapping_add((*script_path).len)
                    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t),
            )
        } else {
            _emalloc_huge(
                len.wrapping_add(33 as size_t)
                    .wrapping_add((*script_path).len)
                    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t),
            )
        }
    } else {
        _emalloc(
            len.wrapping_add(33 as size_t)
                .wrapping_add((*script_path).len)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t),
        )
    }) as *mut ::core::ffi::c_char;
    memcpy(
        filename as *mut ::core::ffi::c_void,
        accel_globals.accel_directives.file_cache as *const ::core::ffi::c_void,
        len,
    );
    *filename.offset(len as isize) = '/' as i32 as ::core::ffi::c_char;
    memcpy(
        filename
            .offset(len as isize)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        &raw mut zend_system_id as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        32 as size_t,
    );
    memcpy(
        filename
            .offset(len as isize)
            .offset(33 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        &raw mut (*script_path).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*script_path).len,
    );
    memcpy(
        filename
            .offset(len as isize)
            .offset(33 as ::core::ffi::c_int as isize)
            .offset((*script_path).len as isize) as *mut ::core::ffi::c_void,
        SUFFIX.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
    );
    return filename;
}
unsafe extern "C" fn zend_file_cache_script_write(
    mut fd: ::core::ffi::c_int,
    mut script: *const zend_persistent_script,
    mut info: *const zend_file_cache_metainfo,
    mut buf: *const ::core::ffi::c_void,
    mut s: *const zend_string,
) -> bool {
    let mut written: ssize_t = 0;
    let total_size: ssize_t = (::core::mem::size_of::<zend_file_cache_metainfo>() as usize)
        .wrapping_add((*script).size as usize)
        .wrapping_add((*info).str_size as usize) as ssize_t;
    let vec: [iovec; 3] = [
        iovec {
            iov_base: info as *mut ::core::ffi::c_void,
            iov_len: ::core::mem::size_of::<zend_file_cache_metainfo>() as size_t,
        },
        iovec {
            iov_base: buf as *mut ::core::ffi::c_void,
            iov_len: (*script).size,
        },
        iovec {
            iov_base: &raw const (*s).val as *const ::core::ffi::c_char as *mut ::core::ffi::c_void,
            iov_len: (*info).str_size,
        },
    ];
    written = writev(
        fd,
        &raw const vec as *const iovec,
        (::core::mem::size_of::<[iovec; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<iovec>() as usize) as ::core::ffi::c_int,
    );
    if (written == total_size) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return true_0 != 0;
    }
    *__errno_location() = if written == -(1 as ::core::ffi::c_int) as ssize_t {
        *__errno_location()
    } else {
        EAGAIN
    };
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_file_cache_script_store(
    mut script: *mut zend_persistent_script,
    mut in_shm: bool,
) -> ::core::ffi::c_int {
    let mut fd: ::core::ffi::c_int = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut info: zend_file_cache_metainfo = _zend_file_cache_metainfo {
        magic: [0; 8],
        system_id: [0; 32],
        mem_size: 0,
        str_size: 0,
        script_offset: 0,
        timestamp: 0,
        checksum: 0,
    };
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut buf: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if jit_globals.on {
        return FAILURE as ::core::ffi::c_int;
    }
    if accel_globals.accel_directives.file_cache_read_only {
        return FAILURE as ::core::ffi::c_int;
    }
    filename = zend_file_cache_get_bin_file_path((*script).script.filename);
    if zend_file_cache_mkdir(filename, strlen(accel_globals.accel_directives.file_cache))
        != SUCCESS as ::core::ffi::c_int
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot create directory for file '%s', %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
            strerror(*__errno_location()),
        );
        _efree(filename as *mut ::core::ffi::c_void);
        return FAILURE as ::core::ffi::c_int;
    }
    fd = open(
        filename,
        O_CREAT | O_EXCL | O_RDWR | O_BINARY,
        S_IRUSR | S_IWUSR,
    );
    if fd < 0 as ::core::ffi::c_int {
        if *__errno_location() != EEXIST {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache cannot create file '%s', %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
                strerror(*__errno_location()),
            );
        }
        _efree(filename as *mut ::core::ffi::c_void);
        return FAILURE as ::core::ffi::c_int;
    }
    if flock(fd, LOCK_EX) != 0 as ::core::ffi::c_int {
        close(fd);
        _efree(filename as *mut ::core::ffi::c_void);
        return FAILURE as ::core::ffi::c_int;
    }
    mem = if 0 != 0 {
        if (*script).size.wrapping_add(64 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if (*script).size.wrapping_add(64 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if (*script).size.wrapping_add(64 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if (*script).size.wrapping_add(64 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if (*script).size.wrapping_add(64 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if (*script).size.wrapping_add(64 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if (*script).size.wrapping_add(64 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if (*script).size.wrapping_add(64 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if (*script).size.wrapping_add(64 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if (*script).size.wrapping_add(64 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if (*script).size.wrapping_add(64 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if (*script).size.wrapping_add(64 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if (*script).size.wrapping_add(64 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if (*script).size.wrapping_add(64 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if (*script).size.wrapping_add(64 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if (*script).size.wrapping_add(64 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if (*script).size.wrapping_add(64 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if (*script).size.wrapping_add(64 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if (*script).size.wrapping_add(64 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if (*script).size.wrapping_add(64 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if (*script).size.wrapping_add(64 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if (*script).size.wrapping_add(64 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if (*script).size.wrapping_add(64 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if (*script).size.wrapping_add(64 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if (*script).size.wrapping_add(64 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if (*script).size.wrapping_add(64 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if (*script).size.wrapping_add(64 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if (*script).size.wrapping_add(64 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if (*script).size.wrapping_add(64 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if (*script).size.wrapping_add(64 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if (*script).size.wrapping_add(64 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*script).size.wrapping_add(64 as size_t))
        } else {
            _emalloc_huge((*script).size.wrapping_add(64 as size_t))
        }
    } else {
        _emalloc((*script).size.wrapping_add(64 as size_t))
    };
    buf = ((mem as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
        & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
    accel_globals.mem = zend_string_alloc(
        (4096 as size_t).wrapping_sub((_ZSTR_HEADER_SIZE as size_t).wrapping_add(1 as size_t)),
        0 as ::core::ffi::c_int != 0,
    ) as *mut ::core::ffi::c_void;
    zend_shared_alloc_init_xlat_table();
    if !in_shm {
        (*script).corrupted = true_0 != 0;
    }
    zend_file_cache_serialize(script, &raw mut info, buf);
    if !in_shm {
        (*script).corrupted = false_0 != 0;
    }
    zend_shared_alloc_destroy_xlat_table();
    let s: *mut zend_string = accel_globals.mem as *mut zend_string;
    __msan_unpoison(
        &raw mut info as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_file_cache_metainfo>() as size_t,
    );
    __msan_unpoison(buf, (*script).size);
    info.checksum = zend_adler32(
        ADLER32_INIT as ::core::ffi::c_uint,
        buf as *mut ::core::ffi::c_uchar,
        (*script).size as uint32_t,
    ) as uint32_t;
    info.checksum = zend_adler32(
        info.checksum as ::core::ffi::c_uint,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        info.str_size as uint32_t,
    ) as uint32_t;
    if !zend_file_cache_script_write(fd, script, &raw mut info, buf, s) {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot write to file '%s': %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
            strerror(*__errno_location()),
        );
        zend_string_release_ex(s as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        close(fd);
        _efree(mem);
        unlink(filename);
        _efree(filename as *mut ::core::ffi::c_void);
        return FAILURE as ::core::ffi::c_int;
    }
    zend_string_release_ex(s as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    _efree(mem);
    if flock(fd, LOCK_UN) != 0 as ::core::ffi::c_int {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot unlock file '%s': %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
            strerror(*__errno_location()),
        );
    }
    close(fd);
    _efree(filename as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_file_cache_unserialize_hash(
    mut ht: *mut HashTable,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
    mut func: unserialize_callback_t,
    mut dtor: dtor_func_t,
) {
    (*ht).pDestructor = dtor;
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        if !file_cache_only as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*ht).c2rust_unnamed.arData = (&raw mut (*accel_shared_globals).uninitialized_bucket
                as *mut ::core::ffi::c_char)
                .offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        } else {
            (*ht).c2rust_unnamed.arData =
                (&raw const uninitialized_bucket as *mut ::core::ffi::c_char).offset(
                    ((*ht).nTableMask.wrapping_neg() as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
                        as isize,
                ) as *mut Bucket;
        }
        return;
    }
    if (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char
        >= (*script).mem as *mut ::core::ffi::c_char
        && (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char
            <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
        || (*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*ht).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*ht).c2rust_unnamed.arData.is_null()) {
        (*ht).c2rust_unnamed.arData = (buf as *mut ::core::ffi::c_char)
            .offset((*ht).c2rust_unnamed.arData as size_t as isize)
            as *mut ::core::ffi::c_void as *mut Bucket;
    }
    if php_zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        p = (*ht).c2rust_unnamed.arPacked as *mut zval;
        end = p.offset((*ht).nNumUsed as isize);
        while p < end {
            if zval_get_type(p) as ::core::ffi::c_int != IS_UNDEF {
                func.expect("non-null function pointer")(p, script, buf);
            }
            p = p.offset(1);
        }
    } else {
        let mut p_0: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        let mut end_0: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
        p_0 = (*ht).c2rust_unnamed.arData;
        end_0 = p_0.offset((*ht).nNumUsed as isize);
        while p_0 < end_0 {
            if zval_get_type(&raw mut (*p_0).val) as ::core::ffi::c_int != IS_UNDEF {
                if php_zend_type_core::ptr_is_present((*p_0).key.is_null()) {
                    if (*p_0).key as size_t & 1 as size_t != 0 {
                        (*p_0).key = zend_file_cache_unserialize_interned(
                            (*p_0).key as *mut zend_string,
                            !(*script).corrupted,
                        ) as *mut zend_string;
                    } else {
                        (*p_0).key = (buf as *mut ::core::ffi::c_char)
                            .offset((*p_0).key as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (*(*p_0).key).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (*(*p_0).key).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (*(*p_0).key).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (*(*p_0).key).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
                func.expect("non-null function pointer")(&raw mut (*p_0).val, script, buf);
            }
            p_0 = p_0.offset(1);
        }
    };
}
unsafe extern "C" fn zend_file_cache_unserialize_ast(
    mut ast: *mut zend_ast,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut i: uint32_t = 0;
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int
    {
        zend_file_cache_unserialize_zval(&raw mut (*(ast as *mut zend_ast_zval)).val, script, buf);
    } else if zend_ast_is_list(ast) {
        let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)).is_null()
                && !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                    as *mut ::core::ffi::c_char
                    >= (*script).mem as *mut ::core::ffi::c_char
                    && *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char
                        <= ((*script).mem as *mut ::core::ffi::c_char)
                            .offset((*script).size as isize)
                    || *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && (*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                            as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
            {
                if !(*(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                    let ref mut fresh39 =
                        *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize);
                    *fresh39 = (buf as *mut ::core::ffi::c_char).offset(
                        *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize) as size_t
                            as isize,
                    ) as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                zend_file_cache_unserialize_ast(
                    *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize),
                    script,
                    buf,
                );
            }
            i = i.wrapping_add(1);
        }
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        let mut z: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        z.value.ptr = (*zend_ast_get_op_array(ast)).op_array as *mut ::core::ffi::c_void;
        z.u1.type_info = IS_PTR as uint32_t;
        zend_file_cache_unserialize_func(&raw mut z, script, buf);
        let ref mut fresh40 = (*zend_ast_get_op_array(ast)).op_array;
        *fresh40 = z.value.ptr as *mut zend_op_array;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        let mut fcc: *mut zend_ast_fcc = ast as *mut zend_ast_fcc;
        if !(*script).corrupted {
            (*fcc).fptr__ptr = zend_map_ptr_new() as *mut zend_function;
        }
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        i = 0 as uint32_t;
        while i < children {
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null()
                && !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                    as *mut ::core::ffi::c_char
                    >= (*script).mem as *mut ::core::ffi::c_char
                    && *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char
                        <= ((*script).mem as *mut ::core::ffi::c_char)
                            .offset((*script).size as isize)
                    || *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                        as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && (*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)
                            as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
            {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null() {
                    let ref mut fresh41 =
                        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize);
                    *fresh41 = (buf as *mut ::core::ffi::c_char).offset(
                        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize) as size_t
                            as isize,
                    ) as *mut ::core::ffi::c_void as *mut zend_ast;
                }
                zend_file_cache_unserialize_ast(
                    *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize),
                    script,
                    buf,
                );
            }
            i = i.wrapping_add(1);
        }
    };
}
unsafe extern "C" fn zend_file_cache_unserialize_zval(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING => {
            if (*zv).value.str_0 as *mut ::core::ffi::c_char
                <= (*script).size as *mut ::core::ffi::c_char
                || (*zv).value.str_0 as size_t & 1 as size_t != 0
            {
                if php_zend_type_core::ptr_is_present((*zv).value.str_0.is_null()) {
                    if (*zv).value.str_0 as size_t & 1 as size_t != 0 {
                        (*zv).value.str_0 = zend_file_cache_unserialize_interned(
                            (*zv).value.str_0 as *mut zend_string,
                            !(*script).corrupted,
                        ) as *mut zend_string;
                    } else {
                        (*zv).value.str_0 = (buf as *mut ::core::ffi::c_char)
                            .offset((*zv).value.str_0 as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (*(*zv).value.str_0).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (*(*zv).value.str_0).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (*(*zv).value.str_0).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (*(*zv).value.str_0).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            }
        }
        IS_ARRAY => {
            if !((*zv).value.arr as *mut ::core::ffi::c_char
                >= (*script).mem as *mut ::core::ffi::c_char
                && (*zv).value.arr as *mut ::core::ffi::c_char
                    <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
                || (*zv).value.arr as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*zv).value.arr as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*zv).value.arr.is_null()) {
                    (*zv).value.arr = (buf as *mut ::core::ffi::c_char)
                        .offset((*zv).value.arr as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_array;
                }
                ht = (*zv).value.arr as *mut HashTable;
                zend_file_cache_unserialize_hash(
                    ht,
                    script,
                    buf,
                    Some(
                        zend_file_cache_unserialize_zval
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                );
            }
        }
        IS_CONSTANT_AST => {
            if !((*zv).value.ast as *mut ::core::ffi::c_char
                >= (*script).mem as *mut ::core::ffi::c_char
                && (*zv).value.ast as *mut ::core::ffi::c_char
                    <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
                || (*zv).value.ast as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*zv).value.ast as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                if php_zend_type_core::ptr_is_present((*zv).value.ast.is_null()) {
                    (*zv).value.ast = (buf as *mut ::core::ffi::c_char)
                        .offset((*zv).value.ast as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_ast_ref;
                }
                zend_file_cache_unserialize_ast(
                    ((*zv).value.ast as *mut ::core::ffi::c_char).offset(::core::mem::size_of::<
                        zend_ast_ref,
                    >()
                        as usize
                        as isize) as *mut zend_ast,
                    script,
                    buf,
                );
            }
        }
        IS_INDIRECT => {
            if php_zend_type_core::ptr_is_present((*zv).value.zv.is_null()) {
                (*zv).value.zv = (buf as *mut ::core::ffi::c_char)
                    .offset((*zv).value.zv as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zval;
            }
        }
        IS_PTR | _ => {}
    };
}
unsafe extern "C" fn zend_file_cache_unserialize_attribute(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut attr: *mut zend_attribute = ::core::ptr::null_mut::<zend_attribute>();
    let mut i: uint32_t = 0;
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = (buf as *mut ::core::ffi::c_char)
            .offset((*zv).value.ptr as size_t as isize)
            as *mut ::core::ffi::c_void;
    }
    attr = (*zv).value.ptr as *mut zend_attribute;
    if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
        if (*attr).name as size_t & 1 as size_t != 0 {
            (*attr).name = zend_file_cache_unserialize_interned((*attr).name, !(*script).corrupted)
                as *mut zend_string;
        } else {
            (*attr).name = (buf as *mut ::core::ffi::c_char).offset((*attr).name as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*attr).name).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*attr).name).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*attr).name).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*attr).name).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*attr).lcname.is_null()) {
        if (*attr).lcname as size_t & 1 as size_t != 0 {
            (*attr).lcname =
                zend_file_cache_unserialize_interned((*attr).lcname, !(*script).corrupted)
                    as *mut zend_string;
        } else {
            (*attr).lcname = (buf as *mut ::core::ffi::c_char)
                .offset((*attr).lcname as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*attr).lcname).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*attr).lcname).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*attr).lcname).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*attr).lcname).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*attr).validation_error.is_null()) {
        if (*attr).validation_error as size_t & 1 as size_t != 0 {
            (*attr).validation_error = zend_file_cache_unserialize_interned(
                (*attr).validation_error,
                !(*script).corrupted,
            ) as *mut zend_string;
        } else {
            (*attr).validation_error = (buf as *mut ::core::ffi::c_char)
                .offset((*attr).validation_error as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*attr).validation_error).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*attr).validation_error).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*attr).validation_error).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*attr).validation_error).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    i = 0 as uint32_t;
    while i < (*attr).argc {
        if !(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
            .name
            .is_null()
        {
            if (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name
                as size_t
                & 1 as size_t
                != 0
            {
                let ref mut fresh37 =
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name;
                *fresh37 = zend_file_cache_unserialize_interned(
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name,
                    !(*script).corrupted,
                ) as *mut zend_string;
            } else {
                let ref mut fresh38 =
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name;
                *fresh38 = (buf as *mut ::core::ffi::c_char).offset(
                    (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name
                        as size_t as isize,
                ) as *mut ::core::ffi::c_void as *mut zend_string;
                if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    (*(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
                        .name)
                        .gc
                        .u
                        .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    (*(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
                        .name)
                        .gc
                        .u
                        .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                    (*(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize))
                        .name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*(*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).name)
                    .gc
                    .u
                    .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
        }
        zend_file_cache_unserialize_zval(
            &raw mut (*(&raw mut (*attr).args as *mut zend_attribute_arg).offset(i as isize)).value,
            script,
            buf,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_type(
    mut type_0: *mut zend_type,
    mut scope: *mut zend_class_entry,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut list: *mut zend_type_list = (*type_0).ptr as *mut zend_type_list;
        if php_zend_type_core::ptr_is_present(list.is_null()) {
            list = (buf as *mut ::core::ffi::c_char).offset(list as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_type_list;
        }
        (*type_0).ptr = list as *mut ::core::ffi::c_void;
        let mut list_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
        let mut _list: *mut zend_type = &raw mut (*list).types as *mut zend_type;
        let mut _end: *const zend_type = _list.offset((*list).num_types as isize);
        while _list < _end as *mut zend_type {
            list_type = _list;
            zend_file_cache_unserialize_type(list_type, scope, script, buf);
            _list = _list.offset(1);
        }
    } else if (*type_0).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
        let mut type_name: *mut zend_string = (*type_0).ptr as *mut zend_string;
        if php_zend_type_core::ptr_is_present(type_name.is_null()) {
            if type_name as size_t & 1 as size_t != 0 {
                type_name = zend_file_cache_unserialize_interned(type_name, !(*script).corrupted)
                    as *mut zend_string;
            } else {
                type_name = (buf as *mut ::core::ffi::c_char).offset(type_name as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_string;
                if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    (*type_name).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    (*type_name).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    (*type_name).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                (*type_name).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                    << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
        }
        (*type_0).ptr = type_name as *mut ::core::ffi::c_void;
        if !(*script).corrupted {
            zend_accel_get_class_name_map_ptr(type_name);
        } else {
            zend_alloc_ce_cache(type_name as *mut zend_string);
        }
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_op_array(
    mut op_array: *mut zend_op_array,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if !(*script).corrupted {
        if op_array != &raw mut (*script).script.main_op_array {
            (*op_array).fn_flags |= ZEND_ACC_IMMUTABLE as uint32_t;
            (*op_array).run_time_cache__ptr = zend_map_ptr_new() as *mut *mut ::core::ffi::c_void;
        } else {
            (*op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        }
        if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
            (*op_array).static_variables_ptr__ptr = zend_map_ptr_new() as *mut HashTable;
        }
    } else {
        (*op_array).fn_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;
        (*op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
        (*op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    }
    if (*op_array).opcodes as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
        && (*op_array).opcodes as *mut ::core::ffi::c_char
            <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
        || (*op_array).opcodes as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*op_array).opcodes as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*op_array).refcount.is_null()) {
        (*op_array).refcount = ::core::ptr::null_mut::<uint32_t>();
        if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
            (*op_array).static_variables = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).static_variables as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut HashTable;
        }
        if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
            (*op_array).literals = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).literals as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        if php_zend_type_core::ptr_is_present((*op_array).opcodes.is_null()) {
            (*op_array).opcodes = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).opcodes as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_op;
        }
        if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
            (*op_array).arg_info =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).arg_info as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_arg_info;
        }
        if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
            (*op_array).vars = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).vars as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_string;
        }
        if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
            if (*op_array).function_name as size_t & 1 as size_t != 0 {
                (*op_array).function_name = zend_file_cache_unserialize_interned(
                    (*op_array).function_name,
                    !(*script).corrupted,
                ) as *mut zend_string;
            } else {
                (*op_array).function_name = (buf as *mut ::core::ffi::c_char)
                    .offset((*op_array).function_name as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut zend_string;
                if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    (*(*op_array).function_name).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    (*(*op_array).function_name).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    (*(*op_array).function_name).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                (*(*op_array).function_name).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
            if (*op_array).filename as size_t & 1 as size_t != 0 {
                (*op_array).filename = zend_file_cache_unserialize_interned(
                    (*op_array).filename,
                    !(*script).corrupted,
                ) as *mut zend_string;
            } else {
                (*op_array).filename = (buf as *mut ::core::ffi::c_char)
                    .offset((*op_array).filename as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut zend_string;
                if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    (*(*op_array).filename).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    (*(*op_array).filename).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    (*(*op_array).filename).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                (*(*op_array).filename).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
            (*op_array).live_range =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).live_range as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_live_range;
        }
        if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
            (*op_array).scope =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).scope as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_class_entry;
        }
        if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
            if (*op_array).doc_comment as size_t & 1 as size_t != 0 {
                (*op_array).doc_comment = zend_file_cache_unserialize_interned(
                    (*op_array).doc_comment,
                    !(*script).corrupted,
                ) as *mut zend_string;
            } else {
                (*op_array).doc_comment = (buf as *mut ::core::ffi::c_char)
                    .offset((*op_array).doc_comment as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut zend_string;
                if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    (*(*op_array).doc_comment).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                } else {
                    (*(*op_array).doc_comment).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    (*(*op_array).doc_comment).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                (*(*op_array).doc_comment).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null())
            && !((*op_array).attributes as *mut ::core::ffi::c_char
                >= (*script).mem as *mut ::core::ffi::c_char
                && (*op_array).attributes as *mut ::core::ffi::c_char
                    <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
                || (*op_array).attributes as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*op_array).attributes as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
            if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
                (*op_array).attributes = (buf as *mut ::core::ffi::c_char)
                    .offset((*op_array).attributes as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut HashTable;
            }
            ht = (*op_array).attributes;
            zend_file_cache_unserialize_hash(
                ht,
                script,
                buf,
                Some(
                    zend_file_cache_unserialize_attribute
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut zend_persistent_script,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
                None,
            );
        }
        if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
            (*op_array).try_catch_array = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).try_catch_array as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_try_catch_element;
        }
        if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
            (*op_array).prototype =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).prototype as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_function;
        }
        if php_zend_type_core::ptr_is_present((*op_array).prop_info.is_null()) {
            (*op_array).prop_info =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).prop_info as size_t as isize)
                    as *mut ::core::ffi::c_void as *const zend_property_info;
        }
        return;
    }
    if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
        let mut ht_0: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
            (*op_array).static_variables = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).static_variables as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut HashTable;
        }
        ht_0 = (*op_array).static_variables;
        zend_file_cache_unserialize_hash(
            ht_0,
            script,
            buf,
            Some(
                zend_file_cache_unserialize_zval
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        );
    }
    if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
            (*op_array).literals = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).literals as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zval;
        }
        p = (*op_array).literals;
        end = p.offset((*op_array).last_literal as isize);
        while p < end {
            zend_file_cache_unserialize_zval(p, script, buf);
            p = p.offset(1);
        }
    }
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end_0: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if php_zend_type_core::ptr_is_present((*op_array).opcodes.is_null()) {
        (*op_array).opcodes = (buf as *mut ::core::ffi::c_char)
            .offset((*op_array).opcodes as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_op;
    }
    opline = (*op_array).opcodes as *mut zend_op;
    end_0 = opline.offset((*op_array).last as isize);
    while opline < end_0 {
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((*op_array).literals.offset((*opline).op1.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((*op_array).literals.offset((*opline).op2.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        }
        if (*opline).opcode as ::core::ffi::c_int == ZEND_OP_DATA
            && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode as ::core::ffi::c_int
                == ZEND_DECLARE_ATTRIBUTED_CONST
        {
            let mut literal: *mut zval = (opline as *mut ::core::ffi::c_char)
                .offset((*opline).op1.constant as int32_t as isize)
                as *mut zval;
            if php_zend_type_core::ptr_is_present((*literal).value.ptr.is_null())
                && !((*literal).value.ptr as *mut ::core::ffi::c_char
                    >= (*script).mem as *mut ::core::ffi::c_char
                    && (*literal).value.ptr as *mut ::core::ffi::c_char
                        <= ((*script).mem as *mut ::core::ffi::c_char)
                            .offset((*script).size as isize)
                    || (*literal).value.ptr as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*literal).value.ptr as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
            {
                let mut ht_1: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*literal).value.ptr.is_null()) {
                    (*literal).value.ptr = (buf as *mut ::core::ffi::c_char)
                        .offset((*literal).value.ptr as size_t as isize)
                        as *mut ::core::ffi::c_void;
                }
                ht_1 = (*literal).value.ptr as *mut HashTable;
                zend_file_cache_unserialize_hash(
                    ht_1,
                    script,
                    buf,
                    Some(
                        zend_file_cache_unserialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    None,
                );
            }
        }
        zend_deserialize_opcode_handler(opline);
        opline = opline.offset(1);
    }
    if php_zend_type_core::ptr_is_present((*op_array).scope.is_null()) {
        (*op_array).scope = (buf as *mut ::core::ffi::c_char)
            .offset((*op_array).scope as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_class_entry;
    }
    if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
        let mut p_0: *mut zend_arg_info = ::core::ptr::null_mut::<zend_arg_info>();
        let mut end_1: *mut zend_arg_info = ::core::ptr::null_mut::<zend_arg_info>();
        if php_zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
            (*op_array).arg_info =
                (buf as *mut ::core::ffi::c_char).offset((*op_array).arg_info as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_arg_info;
        }
        p_0 = (*op_array).arg_info;
        end_1 = p_0.offset((*op_array).num_args as isize);
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            p_0 = p_0.offset(-1);
        }
        if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            end_1 = end_1.offset(1);
        }
        while p_0 < end_1 {
            if !((*p_0).name as *mut ::core::ffi::c_char
                >= (*script).mem as *mut ::core::ffi::c_char
                && (*p_0).name as *mut ::core::ffi::c_char
                    <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
                || (*p_0).name as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && ((*p_0).name as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                if php_zend_type_core::ptr_is_present((*p_0).name.is_null()) {
                    if (*p_0).name as size_t & 1 as size_t != 0 {
                        (*p_0).name =
                            zend_file_cache_unserialize_interned((*p_0).name, !(*script).corrupted)
                                as *mut zend_string;
                    } else {
                        (*p_0).name = (buf as *mut ::core::ffi::c_char)
                            .offset((*p_0).name as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (*(*p_0).name).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (*(*p_0).name).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (*(*p_0).name).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (*(*p_0).name).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            }
            zend_file_cache_unserialize_type(
                &raw mut (*p_0).type_0,
                if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_CLOSURE as uint32_t) {
                    ::core::ptr::null_mut::<zend_class_entry>()
                } else {
                    (*op_array).scope
                },
                script,
                buf,
            );
            p_0 = p_0.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
        let mut p_1: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
        let mut end_2: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
        if php_zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
            (*op_array).vars = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).vars as size_t as isize)
                as *mut ::core::ffi::c_void as *mut *mut zend_string;
        }
        p_1 = (*op_array).vars;
        end_2 = p_1.offset((*op_array).last_var as isize);
        while p_1 < end_2 {
            if !(*p_1 as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
                && *p_1 as *mut ::core::ffi::c_char
                    <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
                || *p_1 as *mut ::core::ffi::c_char
                    >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                    && (*p_1 as *mut ::core::ffi::c_char)
                        < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            {
                if php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                    if *p_1 as size_t & 1 as size_t != 0 {
                        *p_1 = zend_file_cache_unserialize_interned(*p_1, !(*script).corrupted)
                            as *mut zend_string;
                    } else {
                        *p_1 = (buf as *mut ::core::ffi::c_char).offset(*p_1 as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (**p_1).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (**p_1).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (**p_1).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (**p_1).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            }
            p_1 = p_1.offset(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*op_array).num_dynamic_func_defs) {
        if php_zend_type_core::ptr_is_present((*op_array).dynamic_func_defs.is_null()) {
            (*op_array).dynamic_func_defs = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).dynamic_func_defs as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut *mut zend_op_array;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*op_array).num_dynamic_func_defs {
            if !(*(*op_array).dynamic_func_defs.offset(i as isize)).is_null() {
                let ref mut fresh36 = *(*op_array).dynamic_func_defs.offset(i as isize);
                *fresh36 = (buf as *mut ::core::ffi::c_char)
                    .offset(*(*op_array).dynamic_func_defs.offset(i as isize) as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_op_array;
            }
            zend_file_cache_unserialize_op_array(
                *(*op_array).dynamic_func_defs.offset(i as isize),
                script,
                buf,
            );
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        if (*op_array).function_name as size_t & 1 as size_t != 0 {
            (*op_array).function_name = zend_file_cache_unserialize_interned(
                (*op_array).function_name,
                !(*script).corrupted,
            ) as *mut zend_string;
        } else {
            (*op_array).function_name = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).function_name as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*op_array).function_name).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*op_array).function_name).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*op_array).function_name).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*op_array).function_name).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
        if (*op_array).filename as size_t & 1 as size_t != 0 {
            (*op_array).filename =
                zend_file_cache_unserialize_interned((*op_array).filename, !(*script).corrupted)
                    as *mut zend_string;
        } else {
            (*op_array).filename = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).filename as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*op_array).filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*op_array).filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*op_array).filename).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*op_array).filename).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        (*op_array).live_range = (buf as *mut ::core::ffi::c_char)
            .offset((*op_array).live_range as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_live_range;
    }
    if php_zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
        if (*op_array).doc_comment as size_t & 1 as size_t != 0 {
            (*op_array).doc_comment =
                zend_file_cache_unserialize_interned((*op_array).doc_comment, !(*script).corrupted)
                    as *mut zend_string;
        } else {
            (*op_array).doc_comment = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).doc_comment as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*op_array).doc_comment).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*op_array).doc_comment).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*op_array).doc_comment).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*op_array).doc_comment).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null())
        && !((*op_array).attributes as *mut ::core::ffi::c_char
            >= (*script).mem as *mut ::core::ffi::c_char
            && (*op_array).attributes as *mut ::core::ffi::c_char
                <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
            || (*op_array).attributes as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*op_array).attributes as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut ht_2: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
            (*op_array).attributes = (buf as *mut ::core::ffi::c_char)
                .offset((*op_array).attributes as size_t as isize)
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        ht_2 = (*op_array).attributes;
        zend_file_cache_unserialize_hash(
            ht_2,
            script,
            buf,
            Some(
                zend_file_cache_unserialize_attribute
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            None,
        );
    }
    if php_zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
        (*op_array).try_catch_array = (buf as *mut ::core::ffi::c_char)
            .offset((*op_array).try_catch_array as size_t as isize)
            as *mut ::core::ffi::c_void
            as *mut zend_try_catch_element;
    }
    if php_zend_type_core::ptr_is_present((*op_array).prototype.is_null()) {
        (*op_array).prototype = (buf as *mut ::core::ffi::c_char)
            .offset((*op_array).prototype as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*op_array).prop_info.is_null()) {
        (*op_array).prop_info =
            (buf as *mut ::core::ffi::c_char).offset((*op_array).prop_info as size_t as isize)
                as *mut ::core::ffi::c_void as *const zend_property_info;
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_func(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = (buf as *mut ::core::ffi::c_char)
            .offset((*zv).value.ptr as size_t as isize)
            as *mut ::core::ffi::c_void;
    }
    func = (*zv).value.ptr as *mut zend_function;
    zend_file_cache_unserialize_op_array(&raw mut (*func).op_array, script, buf);
}
unsafe extern "C" fn zend_file_cache_unserialize_prop_info(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if !((*zv).value.ptr as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
        && (*zv).value.ptr as *mut ::core::ffi::c_char
            <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
        || (*zv).value.ptr as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*zv).value.ptr as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut prop: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
            (*zv).value.ptr = (buf as *mut ::core::ffi::c_char)
                .offset((*zv).value.ptr as size_t as isize)
                as *mut ::core::ffi::c_void;
        }
        prop = (*zv).value.ptr as *mut zend_property_info;
        if !((*prop).ce as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
            && (*prop).ce as *mut ::core::ffi::c_char
                <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
            || (*prop).ce as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*prop).ce as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            if php_zend_type_core::ptr_is_present((*prop).ce.is_null()) {
                (*prop).ce = (buf as *mut ::core::ffi::c_char).offset((*prop).ce as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut zend_class_entry;
            }
            if php_zend_type_core::ptr_is_present((*prop).name.is_null()) {
                if (*prop).name as size_t & 1 as size_t != 0 {
                    (*prop).name =
                        zend_file_cache_unserialize_interned((*prop).name, !(*script).corrupted)
                            as *mut zend_string;
                } else {
                    (*prop).name =
                        (buf as *mut ::core::ffi::c_char).offset((*prop).name as size_t as isize)
                            as *mut ::core::ffi::c_void as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*prop).name).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        (*(*prop).name).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                        (*(*prop).name).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*prop).name).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
            }
            if php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null()) {
                if php_zend_type_core::ptr_is_present((*prop).doc_comment.is_null()) {
                    if (*prop).doc_comment as size_t & 1 as size_t != 0 {
                        (*prop).doc_comment = zend_file_cache_unserialize_interned(
                            (*prop).doc_comment,
                            !(*script).corrupted,
                        ) as *mut zend_string;
                    } else {
                        (*prop).doc_comment = (buf as *mut ::core::ffi::c_char)
                            .offset((*prop).doc_comment as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (*(*prop).doc_comment).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (*(*prop).doc_comment).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (*(*prop).doc_comment).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (*(*prop).doc_comment).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            }
            if php_zend_type_core::ptr_is_present((*prop).attributes.is_null())
                && !((*prop).attributes as *mut ::core::ffi::c_char
                    >= (*script).mem as *mut ::core::ffi::c_char
                    && (*prop).attributes as *mut ::core::ffi::c_char
                        <= ((*script).mem as *mut ::core::ffi::c_char)
                            .offset((*script).size as isize)
                    || (*prop).attributes as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*prop).attributes as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*prop).attributes.is_null()) {
                    (*prop).attributes = (buf as *mut ::core::ffi::c_char)
                        .offset((*prop).attributes as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut HashTable;
                }
                ht = (*prop).attributes;
                zend_file_cache_unserialize_hash(
                    ht,
                    script,
                    buf,
                    Some(
                        zend_file_cache_unserialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    None,
                );
            }
            if php_zend_type_core::ptr_is_present((*prop).prototype.is_null()) {
                (*prop).prototype = (buf as *mut ::core::ffi::c_char)
                    .offset((*prop).prototype as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *const zend_property_info;
            }
            if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                if php_zend_type_core::ptr_is_present((*prop).hooks.is_null()) {
                    (*prop).hooks = (buf as *mut ::core::ffi::c_char)
                        .offset((*prop).hooks as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut *mut zend_function;
                }
                let mut i: uint32_t = 0 as uint32_t;
                while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                    if !(*(*prop).hooks.offset(i as isize)).is_null() {
                        if !(*(*prop).hooks.offset(i as isize)).is_null() {
                            let ref mut fresh53 = *(*prop).hooks.offset(i as isize);
                            *fresh53 = (buf as *mut ::core::ffi::c_char)
                                .offset(*(*prop).hooks.offset(i as isize) as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_function;
                        }
                        zend_file_cache_unserialize_op_array(
                            &raw mut (**(*prop).hooks.offset(i as isize)).op_array,
                            script,
                            buf,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            zend_file_cache_unserialize_type(&raw mut (*prop).type_0, (*prop).ce, script, buf);
        }
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_class_constant(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if !((*zv).value.ptr as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
        && (*zv).value.ptr as *mut ::core::ffi::c_char
            <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
        || (*zv).value.ptr as *mut ::core::ffi::c_char
            >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
            && ((*zv).value.ptr as *mut ::core::ffi::c_char)
                < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
            (*zv).value.ptr = (buf as *mut ::core::ffi::c_char)
                .offset((*zv).value.ptr as size_t as isize)
                as *mut ::core::ffi::c_void;
        }
        c = (*zv).value.ptr as *mut zend_class_constant;
        if !((*c).ce as *mut ::core::ffi::c_char >= (*script).mem as *mut ::core::ffi::c_char
            && (*c).ce as *mut ::core::ffi::c_char
                <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
            || (*c).ce as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*c).ce as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
        {
            if php_zend_type_core::ptr_is_present((*c).ce.is_null()) {
                (*c).ce = (buf as *mut ::core::ffi::c_char).offset((*c).ce as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_class_entry;
            }
            zend_file_cache_unserialize_zval(&raw mut (*c).value, script, buf);
            if php_zend_type_core::ptr_is_present((*c).doc_comment.is_null()) {
                if php_zend_type_core::ptr_is_present((*c).doc_comment.is_null()) {
                    if (*c).doc_comment as size_t & 1 as size_t != 0 {
                        (*c).doc_comment = zend_file_cache_unserialize_interned(
                            (*c).doc_comment,
                            !(*script).corrupted,
                        ) as *mut zend_string;
                    } else {
                        (*c).doc_comment = (buf as *mut ::core::ffi::c_char)
                            .offset((*c).doc_comment as size_t as isize)
                            as *mut ::core::ffi::c_void
                            as *mut zend_string;
                        if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            (*(*c).doc_comment).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        } else {
                            (*(*c).doc_comment).gc.u.type_info |=
                                (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            (*(*c).doc_comment).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                        (*(*c).doc_comment).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            }
            if php_zend_type_core::ptr_is_present((*c).attributes.is_null())
                && !((*c).attributes as *mut ::core::ffi::c_char
                    >= (*script).mem as *mut ::core::ffi::c_char
                    && (*c).attributes as *mut ::core::ffi::c_char
                        <= ((*script).mem as *mut ::core::ffi::c_char)
                            .offset((*script).size as isize)
                    || (*c).attributes as *mut ::core::ffi::c_char
                        >= (*accel_shared_globals).interned_strings.start
                            as *mut ::core::ffi::c_char
                        && ((*c).attributes as *mut ::core::ffi::c_char)
                            < (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char)
            {
                let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                if php_zend_type_core::ptr_is_present((*c).attributes.is_null()) {
                    (*c).attributes = (buf as *mut ::core::ffi::c_char)
                        .offset((*c).attributes as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut HashTable;
                }
                ht = (*c).attributes;
                zend_file_cache_unserialize_hash(
                    ht,
                    script,
                    buf,
                    Some(
                        zend_file_cache_unserialize_attribute
                            as unsafe extern "C" fn(
                                *mut zval,
                                *mut zend_persistent_script,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    None,
                );
            }
            zend_file_cache_unserialize_type(&raw mut (*c).type_0, (*c).ce, script, buf);
        }
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_class(
    mut zv: *mut zval,
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if php_zend_type_core::ptr_is_present((*zv).value.ptr.is_null()) {
        (*zv).value.ptr = (buf as *mut ::core::ffi::c_char)
            .offset((*zv).value.ptr as size_t as isize)
            as *mut ::core::ffi::c_void;
    }
    ce = (*zv).value.ptr as *mut zend_class_entry;
    if php_zend_type_core::ptr_is_present((*ce).name.is_null()) {
        if (*ce).name as size_t & 1 as size_t != 0 {
            (*ce).name = zend_file_cache_unserialize_interned((*ce).name, !(*script).corrupted)
                as *mut zend_string;
        } else {
            (*ce).name = (buf as *mut ::core::ffi::c_char).offset((*ce).name as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*ce).name).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                    << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*ce).name).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                    << 6 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
                (*(*ce).name).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
            (*(*ce).name).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t) {
        if !(*script).corrupted {
            zend_accel_get_class_name_map_ptr((*ce).name);
        } else {
            zend_alloc_ce_cache((*ce).name as *mut zend_string);
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
        if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
            if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
                if (*ce).c2rust_unnamed.parent_name as size_t & 1 as size_t != 0 {
                    (*ce).c2rust_unnamed.parent_name = zend_file_cache_unserialize_interned(
                        (*ce).c2rust_unnamed.parent_name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    (*ce).c2rust_unnamed.parent_name = (buf as *mut ::core::ffi::c_char)
                        .offset((*ce).c2rust_unnamed.parent_name as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    } else {
                        (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info |=
                            (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                        (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    (*(*ce).c2rust_unnamed.parent_name).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
            }
        } else if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
            (*ce).c2rust_unnamed.parent = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).c2rust_unnamed.parent as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_class_entry;
        }
    }
    zend_file_cache_unserialize_hash(
        &raw mut (*ce).function_table,
        script,
        buf,
        Some(
            zend_file_cache_unserialize_func
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        Some(zend_function_dtor as unsafe extern "C" fn(*mut zval) -> ()),
    );
    if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
            (*ce).default_properties_table = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).default_properties_table as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zval;
        }
        p = (*ce).default_properties_table as *mut zval;
        end = p.offset((*ce).default_properties_count as isize);
        while p < end {
            zend_file_cache_unserialize_zval(p, script, buf);
            p = p.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
        let mut p_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end_0: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
            (*ce).default_static_members_table = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).default_static_members_table as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zval;
        }
        p_0 = (*ce).default_static_members_table as *mut zval;
        end_0 = p_0.offset((*ce).default_static_members_count as isize);
        while p_0 < end_0 {
            zend_file_cache_unserialize_zval(p_0, script, buf);
            p_0 = p_0.offset(1);
        }
    }
    zend_file_cache_unserialize_hash(
        &raw mut (*ce).constants_table,
        script,
        buf,
        Some(
            zend_file_cache_unserialize_class_constant
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        None,
    );
    if php_zend_type_core::ptr_is_present((*ce).info.user.filename.is_null()) {
        if (*ce).info.user.filename as size_t & 1 as size_t != 0 {
            (*ce).info.user.filename = zend_file_cache_unserialize_interned(
                (*ce).info.user.filename,
                !(*script).corrupted,
            ) as *mut zend_string;
        } else {
            (*ce).info.user.filename = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).info.user.filename as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*ce).info.user.filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*ce).info.user.filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*ce).info.user.filename).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*ce).info.user.filename).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).doc_comment.is_null()) {
        if (*ce).doc_comment as size_t & 1 as size_t != 0 {
            (*ce).doc_comment =
                zend_file_cache_unserialize_interned((*ce).doc_comment, !(*script).corrupted)
                    as *mut zend_string;
        } else {
            (*ce).doc_comment = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).doc_comment as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*ce).doc_comment).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*ce).doc_comment).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*ce).doc_comment).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*ce).doc_comment).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).attributes.is_null())
        && !((*ce).attributes as *mut ::core::ffi::c_char
            >= (*script).mem as *mut ::core::ffi::c_char
            && (*ce).attributes as *mut ::core::ffi::c_char
                <= ((*script).mem as *mut ::core::ffi::c_char).offset((*script).size as isize)
            || (*ce).attributes as *mut ::core::ffi::c_char
                >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
                && ((*ce).attributes as *mut ::core::ffi::c_char)
                    < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
    {
        let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if php_zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
            (*ce).attributes = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).attributes as size_t as isize)
                as *mut ::core::ffi::c_void as *mut HashTable;
        }
        ht = (*ce).attributes;
        zend_file_cache_unserialize_hash(
            ht,
            script,
            buf,
            Some(
                zend_file_cache_unserialize_attribute
                    as unsafe extern "C" fn(
                        *mut zval,
                        *mut zend_persistent_script,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            None,
        );
    }
    zend_file_cache_unserialize_hash(
        &raw mut (*ce).properties_info,
        script,
        buf,
        Some(
            zend_file_cache_unserialize_prop_info
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        None,
    );
    if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
        let mut i: uint32_t = 0;
        if php_zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
            (*ce).properties_info_table = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).properties_info_table as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut *mut _zend_property_info;
        }
        i = 0 as uint32_t;
        while i < (*ce).default_properties_count as uint32_t {
            if !(*(*ce).properties_info_table.offset(i as isize)).is_null() {
                let ref mut fresh42 = *(*ce).properties_info_table.offset(i as isize);
                *fresh42 = (buf as *mut ::core::ffi::c_char)
                    .offset(*(*ce).properties_info_table.offset(i as isize) as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut _zend_property_info;
            }
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) {
        let mut i_0: uint32_t = 0;
        if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed_1.interface_names.is_null()) {
            (*ce).c2rust_unnamed_1.interface_names = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).c2rust_unnamed_1.interface_names as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_class_name;
        }
        i_0 = 0 as uint32_t;
        while i_0 < (*ce).num_interfaces {
            if !(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize))
                .name
                .is_null()
            {
                if (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name as size_t
                    & 1 as size_t
                    != 0
                {
                    let ref mut fresh43 =
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name;
                    *fresh43 = zend_file_cache_unserialize_interned(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh44 =
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name;
                    *fresh44 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name
                            as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            if !(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize))
                .lc_name
                .is_null()
            {
                if (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name as size_t
                    & 1 as size_t
                    != 0
                {
                    let ref mut fresh45 =
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name;
                    *fresh45 = zend_file_cache_unserialize_interned(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh46 =
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name;
                    *fresh46 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name
                            as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize))
                            .lc_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize))
                            .lc_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize))
                            .lc_name)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i_0 as isize)).lc_name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_traits) {
        let mut i_1: uint32_t = 0;
        if php_zend_type_core::ptr_is_present((*ce).trait_names.is_null()) {
            (*ce).trait_names = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).trait_names as size_t as isize)
                as *mut ::core::ffi::c_void as *mut zend_class_name;
        }
        i_1 = 0 as uint32_t;
        while i_1 < (*ce).num_traits {
            if !(*(*ce).trait_names.offset(i_1 as isize)).name.is_null() {
                if (*(*ce).trait_names.offset(i_1 as isize)).name as size_t & 1 as size_t != 0 {
                    let ref mut fresh47 = (*(*ce).trait_names.offset(i_1 as isize)).name;
                    *fresh47 = zend_file_cache_unserialize_interned(
                        (*(*ce).trait_names.offset(i_1 as isize)).name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh48 = (*(*ce).trait_names.offset(i_1 as isize)).name;
                    *fresh48 = (buf as *mut ::core::ffi::c_char)
                        .offset((*(*ce).trait_names.offset(i_1 as isize)).name as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*ce).trait_names.offset(i_1 as isize)).name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*ce).trait_names.offset(i_1 as isize)).name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*ce).trait_names.offset(i_1 as isize)).name)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*ce).trait_names.offset(i_1 as isize)).name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            if !(*(*ce).trait_names.offset(i_1 as isize)).lc_name.is_null() {
                if (*(*ce).trait_names.offset(i_1 as isize)).lc_name as size_t & 1 as size_t != 0 {
                    let ref mut fresh49 = (*(*ce).trait_names.offset(i_1 as isize)).lc_name;
                    *fresh49 = zend_file_cache_unserialize_interned(
                        (*(*ce).trait_names.offset(i_1 as isize)).lc_name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh50 = (*(*ce).trait_names.offset(i_1 as isize)).lc_name;
                    *fresh50 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*ce).trait_names.offset(i_1 as isize)).lc_name as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*ce).trait_names.offset(i_1 as isize)).lc_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*ce).trait_names.offset(i_1 as isize)).lc_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*ce).trait_names.offset(i_1 as isize)).lc_name)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*ce).trait_names.offset(i_1 as isize)).lc_name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            i_1 = i_1.wrapping_add(1);
        }
        if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
            let mut p_1: *mut *mut zend_trait_alias =
                ::core::ptr::null_mut::<*mut zend_trait_alias>();
            let mut q: *mut zend_trait_alias = ::core::ptr::null_mut::<zend_trait_alias>();
            if php_zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
                (*ce).trait_aliases = (buf as *mut ::core::ffi::c_char)
                    .offset((*ce).trait_aliases as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_trait_alias;
            }
            p_1 = (*ce).trait_aliases;
            while php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                if php_zend_type_core::ptr_is_present((*p_1).is_null()) {
                    *p_1 = (buf as *mut ::core::ffi::c_char).offset(*p_1 as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_alias;
                }
                q = *p_1;
                if php_zend_type_core::ptr_is_present((*q).trait_method.method_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).trait_method.method_name.is_null()) {
                        if (*q).trait_method.method_name as size_t & 1 as size_t != 0 {
                            (*q).trait_method.method_name = zend_file_cache_unserialize_interned(
                                (*q).trait_method.method_name,
                                !(*script).corrupted,
                            )
                                as *mut zend_string;
                        } else {
                            (*q).trait_method.method_name = (buf as *mut ::core::ffi::c_char)
                                .offset((*q).trait_method.method_name as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (*(*q).trait_method.method_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            } else {
                                (*(*q).trait_method.method_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                (*(*q).trait_method.method_name).gc.u.type_info &=
                                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            }
                            (*(*q).trait_method.method_name).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q).trait_method.class_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).trait_method.class_name.is_null()) {
                        if (*q).trait_method.class_name as size_t & 1 as size_t != 0 {
                            (*q).trait_method.class_name = zend_file_cache_unserialize_interned(
                                (*q).trait_method.class_name,
                                !(*script).corrupted,
                            )
                                as *mut zend_string;
                        } else {
                            (*q).trait_method.class_name = (buf as *mut ::core::ffi::c_char)
                                .offset((*q).trait_method.class_name as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (*(*q).trait_method.class_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            } else {
                                (*(*q).trait_method.class_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                (*(*q).trait_method.class_name).gc.u.type_info &=
                                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            }
                            (*(*q).trait_method.class_name).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q).alias.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q).alias.is_null()) {
                        if (*q).alias as size_t & 1 as size_t != 0 {
                            (*q).alias = zend_file_cache_unserialize_interned(
                                (*q).alias,
                                !(*script).corrupted,
                            ) as *mut zend_string;
                        } else {
                            (*q).alias = (buf as *mut ::core::ffi::c_char)
                                .offset((*q).alias as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (*(*q).alias).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                                    << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            } else {
                                (*(*q).alias).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                                    << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                                (*(*q).alias).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            }
                            (*(*q).alias).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                p_1 = p_1.offset(1);
            }
        }
        if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
            let mut p_2: *mut *mut zend_trait_precedence =
                ::core::ptr::null_mut::<*mut zend_trait_precedence>();
            let mut q_0: *mut zend_trait_precedence =
                ::core::ptr::null_mut::<zend_trait_precedence>();
            let mut j: uint32_t = 0;
            if php_zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
                (*ce).trait_precedences = (buf as *mut ::core::ffi::c_char)
                    .offset((*ce).trait_precedences as size_t as isize)
                    as *mut ::core::ffi::c_void
                    as *mut *mut zend_trait_precedence;
            }
            p_2 = (*ce).trait_precedences;
            while php_zend_type_core::ptr_is_present((*p_2).is_null()) {
                if php_zend_type_core::ptr_is_present((*p_2).is_null()) {
                    *p_2 = (buf as *mut ::core::ffi::c_char).offset(*p_2 as size_t as isize)
                        as *mut ::core::ffi::c_void
                        as *mut zend_trait_precedence;
                }
                q_0 = *p_2;
                if php_zend_type_core::ptr_is_present((*q_0).trait_method.method_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q_0).trait_method.method_name.is_null()) {
                        if (*q_0).trait_method.method_name as size_t & 1 as size_t != 0 {
                            (*q_0).trait_method.method_name = zend_file_cache_unserialize_interned(
                                (*q_0).trait_method.method_name,
                                !(*script).corrupted,
                            )
                                as *mut zend_string;
                        } else {
                            (*q_0).trait_method.method_name = (buf as *mut ::core::ffi::c_char)
                                .offset((*q_0).trait_method.method_name as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (*(*q_0).trait_method.method_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            } else {
                                (*(*q_0).trait_method.method_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                (*(*q_0).trait_method.method_name).gc.u.type_info &=
                                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            }
                            (*(*q_0).trait_method.method_name).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                if php_zend_type_core::ptr_is_present((*q_0).trait_method.class_name.is_null()) {
                    if php_zend_type_core::ptr_is_present((*q_0).trait_method.class_name.is_null()) {
                        if (*q_0).trait_method.class_name as size_t & 1 as size_t != 0 {
                            (*q_0).trait_method.class_name = zend_file_cache_unserialize_interned(
                                (*q_0).trait_method.class_name,
                                !(*script).corrupted,
                            )
                                as *mut zend_string;
                        } else {
                            (*q_0).trait_method.class_name = (buf as *mut ::core::ffi::c_char)
                                .offset((*q_0).trait_method.class_name as size_t as isize)
                                as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (*(*q_0).trait_method.class_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            } else {
                                (*(*q_0).trait_method.class_name).gc.u.type_info |=
                                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                (*(*q_0).trait_method.class_name).gc.u.type_info &=
                                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                            }
                            (*(*q_0).trait_method.class_name).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                        }
                    }
                }
                j = 0 as uint32_t;
                while j < (*q_0).num_excludes {
                    if !(*(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                        .offset(j as isize))
                    .is_null()
                    {
                        if *(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                            .offset(j as isize) as size_t
                            & 1 as size_t
                            != 0
                        {
                            let ref mut fresh51 = *(&raw mut (*q_0).exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize);
                            *fresh51 = zend_file_cache_unserialize_interned(
                                *(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                                    .offset(j as isize),
                                !(*script).corrupted,
                            ) as *mut zend_string;
                        } else {
                            let ref mut fresh52 = *(&raw mut (*q_0).exclude_class_names
                                as *mut *mut zend_string)
                                .offset(j as isize);
                            *fresh52 = (buf as *mut ::core::ffi::c_char).offset(
                                *(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                                    .offset(j as isize) as size_t
                                    as isize,
                            ) as *mut ::core::ffi::c_void
                                as *mut zend_string;
                            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long
                                != 0
                            {
                                (**(&raw mut (*q_0).exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize))
                                .gc
                                .u
                                .type_info |= (((1 as ::core::ffi::c_int)
                                    << 6 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            } else {
                                (**(&raw mut (*q_0).exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize))
                                .gc
                                .u
                                .type_info |= (((1 as ::core::ffi::c_int)
                                    << 6 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                                (**(&raw mut (*q_0).exclude_class_names
                                    as *mut *mut zend_string)
                                    .offset(j as isize))
                                .gc
                                .u
                                .type_info &= !(((1 as ::core::ffi::c_int)
                                    << 8 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                            }
                            (**(&raw mut (*q_0).exclude_class_names as *mut *mut zend_string)
                                .offset(j as isize))
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT)
                                as uint32_t;
                        }
                    }
                    j = j.wrapping_add(1);
                }
                p_2 = p_2.offset(1);
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).constructor.is_null()) {
        (*ce).constructor = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).constructor as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).destructor.is_null()) {
        (*ce).destructor = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).destructor as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).clone.is_null()) {
        (*ce).clone = (buf as *mut ::core::ffi::c_char).offset((*ce).clone as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__get.is_null()) {
        (*ce).__get = (buf as *mut ::core::ffi::c_char).offset((*ce).__get as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__set.is_null()) {
        (*ce).__set = (buf as *mut ::core::ffi::c_char).offset((*ce).__set as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__call.is_null()) {
        (*ce).__call = (buf as *mut ::core::ffi::c_char).offset((*ce).__call as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__serialize.is_null()) {
        (*ce).__serialize = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).__serialize as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__unserialize.is_null()) {
        (*ce).__unserialize = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).__unserialize as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__isset.is_null()) {
        (*ce).__isset = (buf as *mut ::core::ffi::c_char).offset((*ce).__isset as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__unset.is_null()) {
        (*ce).__unset = (buf as *mut ::core::ffi::c_char).offset((*ce).__unset as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__tostring.is_null()) {
        (*ce).__tostring = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).__tostring as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__callstatic.is_null()) {
        (*ce).__callstatic = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).__callstatic as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).__debugInfo.is_null()) {
        (*ce).__debugInfo = (buf as *mut ::core::ffi::c_char)
            .offset((*ce).__debugInfo as size_t as isize)
            as *mut ::core::ffi::c_void as *mut zend_function;
    }
    if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
        if php_zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
            (*ce).iterator_funcs_ptr = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).iterator_funcs_ptr as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_class_iterator_funcs;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_new_iterator.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_new_iterator = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_new_iterator as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_rewind.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_rewind = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_rewind as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_valid.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_valid = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_valid as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_key.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_key = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_key as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_current.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_current = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_current as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).iterator_funcs_ptr).zf_next.is_null() {
            (*(*ce).iterator_funcs_ptr).zf_next = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).iterator_funcs_ptr).zf_next as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
    }
    if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
        if php_zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
            (*ce).arrayaccess_funcs_ptr = (buf as *mut ::core::ffi::c_char)
                .offset((*ce).arrayaccess_funcs_ptr as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_class_arrayaccess_funcs;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetget.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetget = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).arrayaccess_funcs_ptr).zf_offsetget as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetexists.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetexists = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).arrayaccess_funcs_ptr).zf_offsetexists as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetset.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetset = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).arrayaccess_funcs_ptr).zf_offsetset as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
        if !(*(*ce).arrayaccess_funcs_ptr).zf_offsetunset.is_null() {
            (*(*ce).arrayaccess_funcs_ptr).zf_offsetunset = (buf as *mut ::core::ffi::c_char)
                .offset((*(*ce).arrayaccess_funcs_ptr).zf_offsetunset as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_function;
        }
    }
    if !(*script).corrupted {
        (*ce).ce_flags |= ZEND_ACC_IMMUTABLE as uint32_t;
        (*ce).ce_flags &= !ZEND_ACC_FILE_CACHED as uint32_t;
        (*ce).mutable_data__ptr = zend_map_ptr_new() as *mut zend_class_mutable_data;
        if php_zend_type_core::value_is_nonzero((*ce).default_static_members_count) {
            (*ce).static_members_table__ptr = zend_map_ptr_new() as *mut zval;
        }
    } else {
        (*ce).ce_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;
        (*ce).ce_flags |= ZEND_ACC_FILE_CACHED as uint32_t;
        (*ce).mutable_data__ptr = ::core::ptr::null_mut::<zend_class_mutable_data>();
        (*ce).static_members_table__ptr = ::core::ptr::null_mut::<zval>();
    }
    if (*ce).get_iterator.is_some() {
        (*ce).get_iterator = Some(
            zend_hooked_object_get_iterator
                as unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zval,
                    ::core::ffi::c_int,
                ) -> *mut zend_object_iterator,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zval,
                    ::core::ffi::c_int,
                ) -> *mut zend_object_iterator,
            >;
    }
    (*ce).default_object_handlers = if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
        &raw mut zend_enum_object_handlers as *const zend_object_handlers
    } else {
        &raw const std_object_handlers
    };
}
unsafe extern "C" fn zend_file_cache_unserialize_warnings(
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present((*script).warnings.is_null()) {
        if php_zend_type_core::ptr_is_present((*script).warnings.is_null()) {
            (*script).warnings =
                (buf as *mut ::core::ffi::c_char).offset((*script).warnings as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut *mut zend_error_info;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*script).num_warnings {
            if !(*(*script).warnings.offset(i as isize)).is_null() {
                let ref mut fresh31 = *(*script).warnings.offset(i as isize);
                *fresh31 = (buf as *mut ::core::ffi::c_char)
                    .offset(*(*script).warnings.offset(i as isize) as size_t as isize)
                    as *mut ::core::ffi::c_void as *mut zend_error_info;
            }
            if !(**(*script).warnings.offset(i as isize)).filename.is_null() {
                if (**(*script).warnings.offset(i as isize)).filename as size_t & 1 as size_t != 0 {
                    let ref mut fresh32 = (**(*script).warnings.offset(i as isize)).filename;
                    *fresh32 = zend_file_cache_unserialize_interned(
                        (**(*script).warnings.offset(i as isize)).filename,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh33 = (**(*script).warnings.offset(i as isize)).filename;
                    *fresh33 = (buf as *mut ::core::ffi::c_char).offset(
                        (**(*script).warnings.offset(i as isize)).filename as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(**(*script).warnings.offset(i as isize)).filename)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(**(*script).warnings.offset(i as isize)).filename)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(**(*script).warnings.offset(i as isize)).filename)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(**(*script).warnings.offset(i as isize)).filename)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            if !(**(*script).warnings.offset(i as isize)).message.is_null() {
                if (**(*script).warnings.offset(i as isize)).message as size_t & 1 as size_t != 0 {
                    let ref mut fresh34 = (**(*script).warnings.offset(i as isize)).message;
                    *fresh34 = zend_file_cache_unserialize_interned(
                        (**(*script).warnings.offset(i as isize)).message,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh35 = (**(*script).warnings.offset(i as isize)).message;
                    *fresh35 = (buf as *mut ::core::ffi::c_char).offset(
                        (**(*script).warnings.offset(i as isize)).message as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(**(*script).warnings.offset(i as isize)).message)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(**(*script).warnings.offset(i as isize)).message)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(**(*script).warnings.offset(i as isize)).message)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(**(*script).warnings.offset(i as isize)).message)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_file_cache_unserialize_early_bindings(
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_present((*script).early_bindings.is_null()) {
        if php_zend_type_core::ptr_is_present((*script).early_bindings.is_null()) {
            (*script).early_bindings = (buf as *mut ::core::ffi::c_char)
                .offset((*script).early_bindings as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_early_binding;
        }
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*script).num_early_bindings {
            if !(*(*script).early_bindings.offset(i as isize))
                .lcname
                .is_null()
            {
                if (*(*script).early_bindings.offset(i as isize)).lcname as size_t & 1 as size_t
                    != 0
                {
                    let ref mut fresh25 = (*(*script).early_bindings.offset(i as isize)).lcname;
                    *fresh25 = zend_file_cache_unserialize_interned(
                        (*(*script).early_bindings.offset(i as isize)).lcname,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh26 = (*(*script).early_bindings.offset(i as isize)).lcname;
                    *fresh26 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*script).early_bindings.offset(i as isize)).lcname as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*script).early_bindings.offset(i as isize)).lcname)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*script).early_bindings.offset(i as isize)).lcname)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*script).early_bindings.offset(i as isize)).lcname)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*script).early_bindings.offset(i as isize)).lcname)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            if !(*(*script).early_bindings.offset(i as isize))
                .rtd_key
                .is_null()
            {
                if (*(*script).early_bindings.offset(i as isize)).rtd_key as size_t & 1 as size_t
                    != 0
                {
                    let ref mut fresh27 = (*(*script).early_bindings.offset(i as isize)).rtd_key;
                    *fresh27 = zend_file_cache_unserialize_interned(
                        (*(*script).early_bindings.offset(i as isize)).rtd_key,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh28 = (*(*script).early_bindings.offset(i as isize)).rtd_key;
                    *fresh28 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*script).early_bindings.offset(i as isize)).rtd_key as size_t as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*script).early_bindings.offset(i as isize)).rtd_key)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*script).early_bindings.offset(i as isize)).rtd_key)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*script).early_bindings.offset(i as isize)).rtd_key)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*script).early_bindings.offset(i as isize)).rtd_key)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            if !(*(*script).early_bindings.offset(i as isize))
                .lc_parent_name
                .is_null()
            {
                if (*(*script).early_bindings.offset(i as isize)).lc_parent_name as size_t
                    & 1 as size_t
                    != 0
                {
                    let ref mut fresh29 =
                        (*(*script).early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh29 = zend_file_cache_unserialize_interned(
                        (*(*script).early_bindings.offset(i as isize)).lc_parent_name,
                        !(*script).corrupted,
                    ) as *mut zend_string;
                } else {
                    let ref mut fresh30 =
                        (*(*script).early_bindings.offset(i as isize)).lc_parent_name;
                    *fresh30 = (buf as *mut ::core::ffi::c_char).offset(
                        (*(*script).early_bindings.offset(i as isize)).lc_parent_name as size_t
                            as isize,
                    ) as *mut ::core::ffi::c_void
                        as *mut zend_string;
                    if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*(*script).early_bindings.offset(i as isize)).lc_parent_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    } else {
                        (*(*(*script).early_bindings.offset(i as isize)).lc_parent_name)
                            .gc
                            .u
                            .type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                        (*(*(*script).early_bindings.offset(i as isize)).lc_parent_name)
                            .gc
                            .u
                            .type_info &= !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT)
                            as uint32_t;
                    }
                    (*(*(*script).early_bindings.offset(i as isize)).lc_parent_name)
                        .gc
                        .u
                        .type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_file_cache_unserialize(
    mut script: *mut zend_persistent_script,
    mut buf: *mut ::core::ffi::c_void,
) {
    (*script).mem = buf;
    if php_zend_type_core::ptr_is_present((*script).script.filename.is_null()) {
        if (*script).script.filename as size_t & 1 as size_t != 0 {
            (*script).script.filename = zend_file_cache_unserialize_interned(
                (*script).script.filename,
                !(*script).corrupted,
            ) as *mut zend_string;
        } else {
            (*script).script.filename = (buf as *mut ::core::ffi::c_char)
                .offset((*script).script.filename as size_t as isize)
                as *mut ::core::ffi::c_void
                as *mut zend_string;
            if !(*script).corrupted as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*(*script).script.filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            } else {
                (*(*script).script.filename).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                (*(*script).script.filename).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            (*(*script).script.filename).gc.u.type_info &=
                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
    }
    zend_file_cache_unserialize_hash(
        &raw mut (*script).script.class_table,
        script,
        buf,
        Some(
            zend_file_cache_unserialize_class
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        Some(destroy_zend_class as unsafe extern "C" fn(*mut zval) -> ()),
    );
    zend_file_cache_unserialize_hash(
        &raw mut (*script).script.function_table,
        script,
        buf,
        Some(
            zend_file_cache_unserialize_func
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut zend_persistent_script,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        Some(zend_function_dtor as unsafe extern "C" fn(*mut zval) -> ()),
    );
    zend_file_cache_unserialize_op_array(&raw mut (*script).script.main_op_array, script, buf);
    zend_file_cache_unserialize_warnings(script, buf);
    zend_file_cache_unserialize_early_bindings(script, buf);
}
static mut file_cache_validate_success_script: zend_persistent_script = _zend_persistent_script {
    script: _zend_script {
        filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
        main_op_array: _zend_op_array {
            type_0: 0,
            arg_flags: [0; 3],
            fn_flags: 0,
            function_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
            scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
            prototype: ::core::ptr::null::<zend_function>() as *mut zend_function,
            num_args: 0,
            required_num_args: 0,
            arg_info: ::core::ptr::null::<zend_arg_info>() as *mut zend_arg_info,
            attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
            run_time_cache__ptr: ::core::ptr::null::<*mut ::core::ffi::c_void>()
                as *mut *mut ::core::ffi::c_void,
            doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
            T: 0,
            prop_info: ::core::ptr::null::<zend_property_info>(),
            cache_size: 0,
            last_var: 0,
            last: 0,
            opcodes: ::core::ptr::null::<zend_op>() as *mut zend_op,
            static_variables_ptr__ptr: ::core::ptr::null::<HashTable>() as *mut HashTable,
            static_variables: ::core::ptr::null::<HashTable>() as *mut HashTable,
            vars: ::core::ptr::null::<*mut zend_string>() as *mut *mut zend_string,
            refcount: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            last_live_range: 0,
            last_try_catch: 0,
            live_range: ::core::ptr::null::<zend_live_range>() as *mut zend_live_range,
            try_catch_array: ::core::ptr::null::<zend_try_catch_element>()
                as *mut zend_try_catch_element,
            filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
            line_start: 0,
            line_end: 0,
            last_literal: 0,
            num_dynamic_func_defs: 0,
            literals: ::core::ptr::null::<zval>() as *mut zval,
            dynamic_func_defs: ::core::ptr::null::<*mut zend_op_array>() as *mut *mut zend_op_array,
            reserved: [::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void; 6],
        },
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
        class_table: _zend_array {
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
    },
    compiler_halt_offset: 0,
    ping_auto_globals_mask: 0,
    timestamp: 0,
    corrupted: false,
    is_phar: false,
    empty: false,
    num_warnings: 0,
    num_early_bindings: 0,
    warnings: ::core::ptr::null::<*mut zend_error_info>() as *mut *mut zend_error_info,
    early_bindings: ::core::ptr::null::<zend_early_binding>() as *mut zend_early_binding,
    mem: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    size: 0,
    dynamic_members: zend_persistent_script_dynamic_members {
        last_used: 0,
        hits: 0,
        memory_consumption: 0,
        revalidate: 0,
    },
};
#[no_mangle]
pub unsafe extern "C" fn zend_file_cache_script_load(
    mut file_handle: *mut zend_file_handle,
) -> *mut zend_persistent_script {
    return zend_file_cache_script_load_ex(file_handle, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_file_cache_script_load_ex(
    mut file_handle: *mut zend_file_handle,
    mut validate_only: bool,
) -> *mut zend_persistent_script {
    let mut current_block: u64;
    let mut full_path: *mut zend_string = (*file_handle).opened_path as *mut zend_string;
    let mut fd: ::core::ffi::c_int = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut script: *mut zend_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    let mut info: zend_file_cache_metainfo = _zend_file_cache_metainfo {
        magic: [0; 8],
        system_id: [0; 32],
        mem_size: 0,
        str_size: 0,
        script_offset: 0,
        timestamp: 0,
        checksum: 0,
    };
    let mut bucket: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut checkpoint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut buf: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut cache_it: bool = true_0 != 0;
    let mut actual_checksum: ::core::ffi::c_uint = 0;
    let mut ok: bool = false;
    let mut orig_map_ptr_last: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(full_path.is_null()) {
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    filename = zend_file_cache_get_bin_file_path(full_path);
    fd = open(filename, O_RDONLY | O_BINARY);
    if fd < 0 as ::core::ffi::c_int {
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if flock(fd, LOCK_SH) != 0 as ::core::ffi::c_int {
        close(fd);
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if read(
        fd,
        &raw mut info as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zend_file_cache_metainfo>() as size_t,
    ) as usize
        != ::core::mem::size_of::<zend_file_cache_metainfo>() as usize
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot read from file '%s' (info)\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        flock(fd, LOCK_UN);
        close(fd);
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if memcmp(
        &raw mut info.magic as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        b"OPCACHE\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        8 as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot read from file '%s' (wrong header)\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        flock(fd, LOCK_UN);
        close(fd);
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if memcmp(
        &raw mut info.system_id as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw mut zend_system_id as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        32 as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot read from file '%s' (wrong \"system_id\")\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        flock(fd, LOCK_UN);
        close(fd);
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.validate_timestamps as ::core::ffi::c_int)
        && zend_get_file_handle_timestamp(file_handle, ::core::ptr::null_mut::<size_t>())
            != info.timestamp
    {
        if flock(fd, LOCK_UN) != 0 as ::core::ffi::c_int {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache cannot unlock file '%s'\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        close(fd);
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if validate_only {
        if flock(fd, LOCK_UN) != 0 as ::core::ffi::c_int {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache cannot unlock file '%s'\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        close(fd);
        _efree(filename as *mut ::core::ffi::c_void);
        return &raw mut file_cache_validate_success_script;
    }
    checkpoint = zend_arena_checkpoint(compiler_globals.arena);
    mem = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        info.mem_size
            .wrapping_add(info.str_size)
            .wrapping_add(64 as size_t),
    );
    mem = ((mem as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
        & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
    if read(fd, mem, info.mem_size.wrapping_add(info.str_size))
        != info.mem_size.wrapping_add(info.str_size) as ssize_t
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot read from file '%s' (mem)\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        flock(fd, LOCK_UN);
        close(fd);
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        zend_arena_release(&raw mut compiler_globals.arena, checkpoint);
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if flock(fd, LOCK_UN) != 0 as ::core::ffi::c_int {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache cannot unlock file '%s'\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    close(fd);
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.file_cache_consistency_checks as ::core::ffi::c_int) && {
        actual_checksum = zend_adler32(
            ADLER32_INIT as ::core::ffi::c_uint,
            mem as *mut ::core::ffi::c_uchar,
            info.mem_size.wrapping_add(info.str_size) as uint32_t,
        );
        actual_checksum != info.checksum
    } {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"corrupted file '%s' excepted checksum: 0x%08x actual checksum: 0x%08x\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            filename,
            info.checksum,
            actual_checksum,
        );
        if !accel_globals.accel_directives.file_cache_read_only {
            unlink(filename);
        }
        zend_arena_release(&raw mut compiler_globals.arena, checkpoint);
        _efree(filename as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if !file_cache_only
        && !(*accel_shared_globals).restart_in_progress
        && !(*accel_shared_globals).restart_pending
        && !(*smm_shared_globals).memory_exhausted
        && accelerator_shm_read_lock() as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        zend_shared_alloc_lock();
        bucket = zend_accel_hash_find_entry(&raw mut (*accel_shared_globals).hash, full_path);
        if php_zend_type_core::ptr_is_present(bucket.is_null()) {
            script = zend_accel_hash_entry_data(bucket) as *mut zend_persistent_script;
            if !(*script).corrupted {
                zend_shared_alloc_unlock();
                zend_arena_release(&raw mut compiler_globals.arena, checkpoint);
                _efree(filename as *mut ::core::ffi::c_void);
                return script;
            }
        }
        if zend_accel_hash_is_full(&raw mut (*accel_shared_globals).hash) {
            zend_accel_error(
                ACCEL_LOG_DEBUG,
                b"No more entries in hash table!\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*smm_shared_globals).memory_exhausted = 1 as ::core::ffi::c_int != 0;
            zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_HASH);
            zend_shared_alloc_unlock();
            current_block = 8622135560606794815;
        } else {
            buf = zend_shared_alloc_aligned(info.mem_size);
            if php_zend_type_core::ptr_is_absent(buf.is_null()) {
                zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_OOM);
                zend_shared_alloc_unlock();
                current_block = 8622135560606794815;
            } else {
                memcpy(buf, mem, info.mem_size);
                zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
                orig_map_ptr_last = compiler_globals.map_ptr_last;
                zend_accel_pending_ce_cache_begin();
                current_block = 8062065914618164218;
            }
        }
    } else {
        current_block = 8622135560606794815;
    }
    loop {
        match current_block {
            8622135560606794815 => {
                buf = mem;
                cache_it = false_0 != 0;
                current_block = 8062065914618164218;
            }
            _ => {
                accel_globals.mem = (mem as *mut ::core::ffi::c_char).offset(info.mem_size as isize)
                    as *mut ::core::ffi::c_void;
                script = (buf as *mut ::core::ffi::c_char).offset(info.script_offset as isize)
                    as *mut zend_persistent_script;
                (*script).corrupted = !cache_it;
                ok = true_0 != 0;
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
                    zend_file_cache_unserialize(script, buf);
                } else {
                    executor_globals.bailout = __orig_bailout;
                    ok = false_0 != 0;
                }
                executor_globals.bailout = __orig_bailout;
                if !ok {
                    if cache_it {
                        zend_accel_pending_ce_cache_discard();
                        compiler_globals.map_ptr_last = orig_map_ptr_last;
                        zend_shared_alloc_unlock();
                        current_block = 8622135560606794815;
                    } else {
                        zend_arena_release(&raw mut compiler_globals.arena, checkpoint);
                        _efree(filename as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<zend_persistent_script>();
                    }
                } else {
                    (*script).corrupted = false_0 != 0;
                    if cache_it {
                        (*accel_shared_globals).map_ptr_last = compiler_globals.map_ptr_last;
                        zend_accel_pending_ce_cache_commit();
                        (*script).dynamic_members.last_used = accel_globals.request_time;
                        zend_accel_hash_update(
                            &raw mut (*accel_shared_globals).hash,
                            (*script).script.filename,
                            0 as ::core::ffi::c_int != 0,
                            script as *mut ::core::ffi::c_void,
                        );
                        zend_shared_alloc_unlock();
                        zend_accel_error(
                            ACCEL_LOG_INFO,
                            b"File cached script loaded into memory '%s'\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*script).script.filename).val as *mut ::core::ffi::c_char,
                        );
                        zend_arena_release(&raw mut compiler_globals.arena, checkpoint);
                    }
                    _efree(filename as *mut ::core::ffi::c_void);
                    return script;
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_file_cache_invalidate(mut full_path: *mut zend_string) {
    if accel_globals.accel_directives.file_cache_read_only {
        return;
    }
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    filename = zend_file_cache_get_bin_file_path(full_path);
    unlink(filename);
    _efree(filename as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn zend_shared_alloc_aligned(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = zend_shared_alloc(size.wrapping_add(64 as size_t));
    return ((p as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
        & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
}
pub const ADLER32_INIT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_EXCL: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
pub const S_IRWXU: ::core::ffi::c_int = __S_IREAD | __S_IWRITE | __S_IEXEC;
pub const LOCK_SH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_UN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const __S_IEXEC: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const EEXIST: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_stack_frame {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_rec {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _sym_node {
    _private: [u8; 0],
}
