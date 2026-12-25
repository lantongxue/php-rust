// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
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
pub struct _zend_mm_heap {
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
    fn zend_print_zval(expr: *mut zval, indent: ::core::ffi::c_int) -> size_t;
    fn zend_is_auto_global(name: *mut zend_string) -> bool;
    fn zend_get_type_by_const(type_0: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn is_zend_mm() -> bool;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_memory_peak_usage(real_usage: bool) -> size_t;
    fn zend_mm_set_heap(new_heap: *mut zend_mm_heap) -> *mut zend_mm_heap;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    static mut core_globals: _php_core_globals;
    fn phpdbg_original_heap_sigsafe_mem() -> *mut zend_mm_heap;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_out_internal(
        fd: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_print_breakpoints(type_0: zend_ulong);
    static mut phpdbg_globals: zend_phpdbg_globals;
    static phpdbg_prompt_commands: [phpdbg_command_t; 0];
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type pthread_t = ::core::ffi::c_ulong;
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
pub type zend_off_t = int64_t;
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
pub type zend_mm_heap = _zend_mm_heap;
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
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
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
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_25,
    pub _timer: C2RustUnnamed_24,
    pub _rt: C2RustUnnamed_23,
    pub _sigchld: C2RustUnnamed_22,
    pub _sigfault: C2RustUnnamed_19,
    pub _sigpoll: C2RustUnnamed_18,
    pub _sigsys: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub _addr_bnd: C2RustUnnamed_21,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_26,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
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
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
pub type zend_auto_global_callback = Option<
    unsafe extern "C" fn(*mut zend_string) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_auto_global {
    pub name: *mut zend_string,
    pub auto_global_callback: zend_auto_global_callback,
    pub jit: bool,
    pub armed: bool,
}
pub type zend_auto_global = _zend_auto_global;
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_signal_safe_mem {
    pub mem: *mut ::core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut zend_mm_heap,
    pub old_heap: *mut zend_mm_heap,
}
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_27 = 7;
pub const P_STDERR: C2RustUnnamed_27 = 6;
pub const P_STDOUT: C2RustUnnamed_27 = 5;
pub const P_WRITE: C2RustUnnamed_27 = 4;
pub const P_WRITELN: C2RustUnnamed_27 = 3;
pub const P_NOTICE: C2RustUnnamed_27 = 2;
pub const P_ERROR: C2RustUnnamed_27 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_29,
    pub ptr: C2RustUnnamed_28,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_28 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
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
pub union C2RustUnnamed_29 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_31,
    pub method: C2RustUnnamed_30,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_30 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_command_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub tip: *const ::core::ffi::c_char,
    pub tip_len: size_t,
    pub alias: ::core::ffi::c_char,
    pub handler: phpdbg_command_handler_t,
    pub subs: *const phpdbg_command_t,
    pub args: *mut ::core::ffi::c_char,
    pub parent: *const phpdbg_command_t,
    pub flags: bool,
}
pub type phpdbg_command_t = _phpdbg_command_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_frame_t {
    pub num: ::core::ffi::c_int,
    pub generator: *mut zend_generator,
    pub execute_data: *mut zend_execute_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_lexer_data {
    pub len: ::core::ffi::c_uint,
    pub text: *mut ::core::ffi::c_uchar,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub marker: *mut ::core::ffi::c_uchar,
    pub ctxmarker: *mut ::core::ffi::c_uchar,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_33,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_32 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_element {
    pub id: uint32_t,
    pub watch: *mut phpdbg_watchpoint_t,
    pub flags: ::core::ffi::c_char,
    pub child: *mut _phpdbg_watch_element,
    pub parent: *mut _phpdbg_watch_element,
    pub child_container: HashTable,
    pub parent_container: *mut HashTable,
    pub name_in_parent: *mut zend_string,
    pub str_0: *mut zend_string,
    pub backup: C2RustUnnamed_34,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_34 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_entry {
    pub next: *mut phpdbg_oplog_entry,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub filename: *mut zend_string,
    pub opcodes: *mut zend_op,
    pub op: *mut zend_op,
}
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phpdbg_globals {
    pub bp: [HashTable; 11],
    pub registered: HashTable,
    pub seek: HashTable,
    pub seek_ex: *mut zend_execute_data,
    pub handled_exception: *mut zend_object,
    pub frame: phpdbg_frame_t,
    pub last_line: uint32_t,
    pub cur_command: *mut ::core::ffi::c_char,
    pub lexer: phpdbg_lexer_data,
    pub parser_stack: *mut phpdbg_param_t,
    pub old_sigsegv_signal: sigaction,
    pub watch_userfaultfd: ::core::ffi::c_int,
    pub watch_userfault_thread: pthread_t,
    pub watchpoint_tree: phpdbg_btree,
    pub watch_HashTables: phpdbg_btree,
    pub watch_elements: HashTable,
    pub watch_collisions: HashTable,
    pub watch_recreation: HashTable,
    pub watch_free: HashTable,
    pub watchlist_mem: *mut HashTable,
    pub original_watchlist_mem: *mut HashTable,
    pub watchlist_mem_backup: *mut HashTable,
    pub watchpoint_hit: bool,
    pub original_free_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    >,
    pub watch_tmp: *mut phpdbg_watch_element,
    pub exec: *mut ::core::ffi::c_char,
    pub exec_len: size_t,
    pub ops: *mut zend_op_array,
    pub retval: zval,
    pub bp_count: ::core::ffi::c_int,
    pub vmret: ::core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub init_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >,
    pub file_sources: HashTable,
    pub oplog_arena: *mut zend_arena,
    pub oplog_list: *mut phpdbg_oplog_list,
    pub oplog_cur: *mut phpdbg_oplog_entry,
    pub io: [C2RustUnnamed_36; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_35,
    pub req_id: zend_ulong,
    pub prompt: [*mut ::core::ffi::c_char; 2],
    pub colors: [*const phpdbg_color_t; 3],
    pub buffer: *mut ::core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut FILE,
    pub orig_url_wrap_php: *const php_stream_wrapper,
    pub input_buffer: [::core::ffi::c_char; 500],
    pub input_buflen: ::core::ffi::c_int,
    pub sigsafe_mem: phpdbg_signal_safe_mem,
    pub sigsegv_bailout: *mut sigjmp_buf,
    pub flags: uint64_t,
    pub sapi_name_ptr: *mut ::core::ffi::c_char,
    pub lines: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_35 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_36 {
    pub fd: ::core::ffi::c_int,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_SYM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPLINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_COND: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPCODE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FUNCTION_OPLINE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD_OPLINE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_OPLINE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PHPDBG_IN_SIGNAL_HANDLER: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 31 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_info_commands: [phpdbg_command_t; 11] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 11];
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_break(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_print_breakpoints(PHPDBG_BREAK_FILE as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_SYM as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_METHOD as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_OPLINE as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_FILE_OPLINE as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_FUNCTION_OPLINE as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_METHOD_OPLINE as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_COND as zend_ulong);
    phpdbg_print_breakpoints(PHPDBG_BREAK_OPCODE as zend_ulong);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_files(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut fname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Included files: %d\0" as *const u8 as *const ::core::ffi::c_char,
            zend_hash_num_elements(&raw mut executor_globals.included_files),
        );
    } else {
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Could not fetch included file count, invalid data source\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    phpdbg_globals.sigsegv_bailout = __orig_bailout;
    let mut __orig_bailout_0: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
    let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    phpdbg_globals.sigsegv_bailout = &raw mut __bailout_0;
    if __sigsetjmp(&raw mut __bailout_0 as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        let mut __ht: *const HashTable = &raw mut executor_globals.included_files;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                fname = (*_p).key as *mut zend_string;
                phpdbg_print(
                    P_WRITELN as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"File: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*fname).val as *mut ::core::ffi::c_char,
                );
            }
            _p = _p.offset(1);
        }
    } else {
        phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Could not fetch file name, invalid data source, aborting included file listing\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_error(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(core_globals.last_error_message.is_null()) {
        let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Last error: %s at %s line %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*core_globals.last_error_message).val
                    as *mut ::core::ffi::c_char,
                &raw mut (*core_globals.last_error_file).val as *mut ::core::ffi::c_char,
                core_globals.last_error_lineno,
            );
        } else {
            phpdbg_globals.sigsegv_bailout = __orig_bailout;
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"No error found!\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
    } else {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No error found!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_constants(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut consts: HashTable = _zend_array {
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
    };
    let mut data: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
    _zend_hash_init(&raw mut consts, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(executor_globals.zend_constants.is_null()) {
        let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            let mut __ht: *const HashTable = executor_globals.zend_constants;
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
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    data = (*_z).value.ptr as *mut zend_constant;
                    if (*data).value.u2.constant_flags >> 8 as ::core::ffi::c_int
                        == PHP_USER_CONSTANT as uint32_t
                    {
                        zend_hash_update_ptr(
                            &raw mut consts,
                            (*data).name as *mut zend_string,
                            data as *mut ::core::ffi::c_void,
                        );
                    }
                }
                _p = _p.offset(1);
            }
        } else {
            phpdbg_globals.sigsegv_bailout = __orig_bailout;
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Cannot fetch all the constants, invalid data source\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
    }
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"User-defined constants (%d)\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut consts),
    );
    if zend_hash_num_elements(&raw mut consts) != 0 {
        phpdbg_out_internal(
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Address            Refs    Type      Constant\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        let mut __ht_0: *const HashTable = &raw mut consts;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                data = (*_z_0).value.ptr as *mut zend_constant;
                match zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int {
                    IS_STRING => {
                        let mut __orig_bailout_0: *mut sigjmp_buf = phpdbg_globals
                            .sigsegv_bailout;
                        let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
                            __jmpbuf: [0; 8],
                            __mask_was_saved: 0,
                            __saved_mask: __sigset_t { __val: [0; 16] },
                        }; 1];
                        phpdbg_globals.sigsegv_bailout = &raw mut __bailout_0;
                        if __sigsetjmp(
                            &raw mut __bailout_0 as *mut __jmp_buf_tag,
                            0 as ::core::ffi::c_int,
                        ) == 0 as ::core::ffi::c_int
                        {
                            phpdbg_print(
                                P_WRITELN as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"%-18p %-7d %-9s %.*s\nstring (%zd) \"%.*s%s\"\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*data).value,
                                if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                    != 0 as ::core::ffi::c_int
                                {
                                    zval_refcount_p(&raw mut (*data).value)
                                } else {
                                    1 as uint32_t
                                },
                                zend_get_type_by_const(
                                    zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                                ),
                                (*(*data).name).len as ::core::ffi::c_int,
                                &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                                (*(*data).value.value.str_0).len,
                                if (*(*data).value.value.str_0).len < 255 as size_t {
                                    (*(*data).value.value.str_0).len as ::core::ffi::c_int
                                } else {
                                    255 as ::core::ffi::c_int
                                },
                                &raw mut (*(*data).value.value.str_0).val
                                    as *mut ::core::ffi::c_char,
                                if (*(*data).value.value.str_0).len > 255 as size_t {
                                    b"...\0" as *const u8 as *const ::core::ffi::c_char
                                } else {
                                    b"\0" as *const u8 as *const ::core::ffi::c_char
                                },
                            );
                        } else {
                            phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
                            phpdbg_print(
                                P_WRITELN as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"%-18p %-7d %-9s %.*s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*data).value,
                                if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                    != 0 as ::core::ffi::c_int
                                {
                                    zval_refcount_p(&raw mut (*data).value)
                                } else {
                                    1 as uint32_t
                                },
                                zend_get_type_by_const(
                                    zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                                ),
                                (*(*data).name).len as ::core::ffi::c_int,
                                &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                            );
                        }
                        phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
                    }
                    IS_TRUE => {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"%-18p %-7d %-9s %.*s\nbool (true)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*data).value,
                            if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_refcount_p(&raw mut (*data).value)
                            } else {
                                1 as uint32_t
                            },
                            zend_get_type_by_const(
                                zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                            ),
                            (*(*data).name).len as ::core::ffi::c_int,
                            &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                        );
                    }
                    IS_FALSE => {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"%-18p %-7d %-9s %.*s\nbool (false)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*data).value,
                            if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_refcount_p(&raw mut (*data).value)
                            } else {
                                1 as uint32_t
                            },
                            zend_get_type_by_const(
                                zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                            ),
                            (*(*data).name).len as ::core::ffi::c_int,
                            &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                        );
                    }
                    IS_LONG => {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"%-18p %-7d %-9s %.*s\nint (%ld)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*data).value,
                            if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_refcount_p(&raw mut (*data).value)
                            } else {
                                1 as uint32_t
                            },
                            zend_get_type_by_const(
                                zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                            ),
                            (*(*data).name).len as ::core::ffi::c_int,
                            &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                            (*data).value.value.lval,
                        );
                    }
                    IS_DOUBLE => {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"%-18p %-7d %-9s %.*s\ndouble (%lf)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*data).value,
                            if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_refcount_p(&raw mut (*data).value)
                            } else {
                                1 as uint32_t
                            },
                            zend_get_type_by_const(
                                zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                            ),
                            (*(*data).name).len as ::core::ffi::c_int,
                            &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                            (*data).value.value.dval,
                        );
                    }
                    _ => {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"%-18p %-7d %-9s %.*s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*data).value,
                            if (*data).value.u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_refcount_p(&raw mut (*data).value)
                            } else {
                                1 as uint32_t
                            },
                            zend_get_type_by_const(
                                zval_get_type(&raw mut (*data).value) as ::core::ffi::c_int,
                            ),
                            (*(*data).name).len as ::core::ffi::c_int,
                            &raw mut (*(*data).name).val as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            _p_0 = _p_0.offset(1);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn phpdbg_arm_auto_global(mut ptrzv: *mut zval) -> ::core::ffi::c_int {
    let mut auto_global: *mut zend_auto_global = (*ptrzv).value.ptr
        as *mut zend_auto_global;
    if (*auto_global).armed {
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_SIGNAL_HANDLER)
        {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Cannot show information about superglobal variable %.*s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*auto_global).name).len as ::core::ffi::c_int,
                &raw mut (*(*auto_global).name).val as *mut ::core::ffi::c_char,
            );
        } else {
            (*auto_global).armed = (*auto_global)
                .auto_global_callback
                .expect("non-null function pointer")((*auto_global).name);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn phpdbg_print_symbols(mut show_globals: bool) -> ::core::ffi::c_int {
    let mut vars: HashTable = _zend_array {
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
    };
    let mut symtable: *mut zend_array = ::core::ptr::null_mut::<zend_array>();
    let mut var: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
        || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
    {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No active op array!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    if show_globals {
        zend_hash_apply(
            compiler_globals.auto_globals,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>,
                apply_func_t,
            >(
                Some(
                    phpdbg_arm_auto_global
                        as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                ),
            ),
        );
        symtable = &raw mut executor_globals.symbol_table;
    } else {
        symtable = zend_rebuild_symbol_table();
        if php_zend_type_core::ptr_is_absent(symtable.is_null()) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"No active symbol table!\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    _zend_hash_init(&raw mut vars, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        let mut __ht: *const HashTable = symtable;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                var = (*_p).key as *mut zend_string;
                data = _z;
                if zend_is_auto_global(var) as ::core::ffi::c_int
                    ^ !show_globals as ::core::ffi::c_int != 0
                {
                    zend_hash_update(
                        &raw mut vars,
                        var as *mut zend_string,
                        data as *mut zval,
                    );
                }
            }
            _p = _p.offset(1);
        }
    } else {
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Cannot fetch all data from the symbol table, invalid data source\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    phpdbg_globals.sigsegv_bailout = __orig_bailout;
    if show_globals {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Superglobal variables (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            zend_hash_num_elements(&raw mut vars),
        );
    } else {
        let mut ops: *mut zend_op_array = &raw mut (*(*executor_globals
            .current_execute_data)
            .func)
            .op_array;
        if php_zend_type_core::ptr_is_present((*ops).function_name.is_null()) {
            if php_zend_type_core::ptr_is_present((*ops).scope.is_null()) {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Variables in %s::%s() (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*ops).scope).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*ops).function_name).val as *mut ::core::ffi::c_char,
                    zend_hash_num_elements(&raw mut vars),
                );
            } else {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Variables in %s() (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ops).function_name).val as *mut ::core::ffi::c_char,
                    zend_hash_num_elements(&raw mut vars),
                );
            }
        } else if php_zend_type_core::ptr_is_present((*ops).filename.is_null()) {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Variables in %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ops).filename).val as *mut ::core::ffi::c_char,
                zend_hash_num_elements(&raw mut vars),
            );
        } else {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Variables @ %p (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                ops,
                zend_hash_num_elements(&raw mut vars),
            );
        }
    }
    if zend_hash_num_elements(&raw mut vars) != 0 {
        phpdbg_out_internal(
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Address            Refs    Type      Variable\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        let mut __ht_0: *const HashTable = &raw mut vars;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                var = (*_p_0).key as *mut zend_string;
                data = _z_0;
                let mut __orig_bailout_0: *mut sigjmp_buf = phpdbg_globals
                    .sigsegv_bailout;
                let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
                    __jmpbuf: [0; 8],
                    __mask_was_saved: 0,
                    __saved_mask: __sigset_t { __val: [0; 16] },
                }; 1];
                phpdbg_globals.sigsegv_bailout = &raw mut __bailout_0;
                if __sigsetjmp(
                    &raw mut __bailout_0 as *mut __jmp_buf_tag,
                    0 as ::core::ffi::c_int,
                ) == 0 as ::core::ffi::c_int
                {
                    let mut isref: *const ::core::ffi::c_char = b"\0" as *const u8
                        as *const ::core::ffi::c_char;
                    loop {
                        match zval_get_type(data) as ::core::ffi::c_int {
                            IS_RESOURCE => {
                                let mut __orig_bailout_1: *mut sigjmp_buf = phpdbg_globals
                                    .sigsegv_bailout;
                                let mut __bailout_1: sigjmp_buf = [__jmp_buf_tag {
                                    __jmpbuf: [0; 8],
                                    __mask_was_saved: 0,
                                    __saved_mask: __sigset_t { __val: [0; 16] },
                                }; 1];
                                phpdbg_globals.sigsegv_bailout = &raw mut __bailout_1;
                                if __sigsetjmp(
                                    &raw mut __bailout_1 as *mut __jmp_buf_tag,
                                    0 as ::core::ffi::c_int,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    let mut type_0: *const ::core::ffi::c_char = zend_rsrc_list_get_rsrc_type(
                                        (*data).value.res,
                                    );
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\n|-------(typeof)------> (%s)\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                        if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                                            type_0
                                        } else {
                                            b"unknown\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                } else {
                                    phpdbg_globals.sigsegv_bailout = __orig_bailout_1;
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\n|-------(typeof)------> (unknown)\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                    );
                                }
                                phpdbg_globals.sigsegv_bailout = __orig_bailout_1;
                                break;
                            }
                            IS_OBJECT => {
                                let mut __orig_bailout_2: *mut sigjmp_buf = phpdbg_globals
                                    .sigsegv_bailout;
                                let mut __bailout_2: sigjmp_buf = [__jmp_buf_tag {
                                    __jmpbuf: [0; 8],
                                    __mask_was_saved: 0,
                                    __saved_mask: __sigset_t { __val: [0; 16] },
                                }; 1];
                                phpdbg_globals.sigsegv_bailout = &raw mut __bailout_2;
                                if __sigsetjmp(
                                    &raw mut __bailout_2 as *mut __jmp_buf_tag,
                                    0 as ::core::ffi::c_int,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\n|-----(instanceof)----> (%s)\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                        &raw mut (*(*(*(*data).value.obj).ce).name).val
                                            as *mut ::core::ffi::c_char,
                                    );
                                } else {
                                    phpdbg_globals.sigsegv_bailout = __orig_bailout_2;
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\n|-----(instanceof)----> (unknown)\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                    );
                                }
                                phpdbg_globals.sigsegv_bailout = __orig_bailout_2;
                                break;
                            }
                            IS_STRING => {
                                let mut __orig_bailout_3: *mut sigjmp_buf = phpdbg_globals
                                    .sigsegv_bailout;
                                let mut __bailout_3: sigjmp_buf = [__jmp_buf_tag {
                                    __jmpbuf: [0; 8],
                                    __mask_was_saved: 0,
                                    __saved_mask: __sigset_t { __val: [0; 16] },
                                }; 1];
                                phpdbg_globals.sigsegv_bailout = &raw mut __bailout_3;
                                if __sigsetjmp(
                                    &raw mut __bailout_3 as *mut __jmp_buf_tag,
                                    0 as ::core::ffi::c_int,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\nstring (%zd) \"%.*s%s\"\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                        (*(*data).value.str_0).len,
                                        if (*(*data).value.str_0).len < 255 as size_t {
                                            (*(*data).value.str_0).len as ::core::ffi::c_int
                                        } else {
                                            255 as ::core::ffi::c_int
                                        },
                                        &raw mut (*(*data).value.str_0).val
                                            as *mut ::core::ffi::c_char,
                                        if (*(*data).value.str_0).len > 255 as size_t {
                                            b"...\0" as *const u8 as *const ::core::ffi::c_char
                                        } else {
                                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                } else {
                                    phpdbg_globals.sigsegv_bailout = __orig_bailout_3;
                                    phpdbg_print(
                                        P_WRITELN as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"%-18p %-7d %-9s %s$%.*s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        data,
                                        if (*data).u1.v.type_flags as ::core::ffi::c_int
                                            != 0 as ::core::ffi::c_int
                                        {
                                            zval_refcount_p(data)
                                        } else {
                                            1 as uint32_t
                                        },
                                        zend_get_type_by_const(
                                            zval_get_type(data) as ::core::ffi::c_int,
                                        ),
                                        isref,
                                        (*var).len as ::core::ffi::c_int,
                                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                                    );
                                }
                                phpdbg_globals.sigsegv_bailout = __orig_bailout_3;
                                break;
                            }
                            IS_TRUE => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%-18p %-7d %-9s %s$%.*s\nbool (true)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    data,
                                    if (*data).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_refcount_p(data)
                                    } else {
                                        1 as uint32_t
                                    },
                                    zend_get_type_by_const(
                                        zval_get_type(data) as ::core::ffi::c_int,
                                    ),
                                    isref,
                                    (*var).len as ::core::ffi::c_int,
                                    &raw mut (*var).val as *mut ::core::ffi::c_char,
                                );
                                break;
                            }
                            IS_FALSE => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%-18p %-7d %-9s %s$%.*s\nbool (false)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    data,
                                    if (*data).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_refcount_p(data)
                                    } else {
                                        1 as uint32_t
                                    },
                                    zend_get_type_by_const(
                                        zval_get_type(data) as ::core::ffi::c_int,
                                    ),
                                    isref,
                                    (*var).len as ::core::ffi::c_int,
                                    &raw mut (*var).val as *mut ::core::ffi::c_char,
                                );
                                break;
                            }
                            IS_LONG => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%-18p %-7d %-9s %s$%.*s\nint (%ld)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    data,
                                    if (*data).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_refcount_p(data)
                                    } else {
                                        1 as uint32_t
                                    },
                                    zend_get_type_by_const(
                                        zval_get_type(data) as ::core::ffi::c_int,
                                    ),
                                    isref,
                                    (*var).len as ::core::ffi::c_int,
                                    &raw mut (*var).val as *mut ::core::ffi::c_char,
                                    (*data).value.lval,
                                );
                                break;
                            }
                            IS_DOUBLE => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%-18p %-7d %-9s %s$%.*s\ndouble (%lf)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    data,
                                    if (*data).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_refcount_p(data)
                                    } else {
                                        1 as uint32_t
                                    },
                                    zend_get_type_by_const(
                                        zval_get_type(data) as ::core::ffi::c_int,
                                    ),
                                    isref,
                                    (*var).len as ::core::ffi::c_int,
                                    &raw mut (*var).val as *mut ::core::ffi::c_char,
                                    (*data).value.dval,
                                );
                                break;
                            }
                            IS_REFERENCE => {
                                isref = b"&\0" as *const u8 as *const ::core::ffi::c_char;
                                data = &raw mut (*(*data).value.ref_0).val as *mut zval;
                            }
                            IS_INDIRECT => {
                                data = (*data).value.zv as *mut zval;
                            }
                            _ => {
                                phpdbg_print(
                                    P_WRITELN as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"%-18p %-7d %-9s %s$%.*s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    data,
                                    if (*data).u1.v.type_flags as ::core::ffi::c_int
                                        != 0 as ::core::ffi::c_int
                                    {
                                        zval_refcount_p(data)
                                    } else {
                                        1 as uint32_t
                                    },
                                    zend_get_type_by_const(
                                        zval_get_type(data) as ::core::ffi::c_int,
                                    ),
                                    isref,
                                    (*var).len as ::core::ffi::c_int,
                                    &raw mut (*var).val as *mut ::core::ffi::c_char,
                                );
                                break;
                            }
                        }
                    }
                } else {
                    phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"%p\tn/a\tn/a\t$%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        data,
                        &raw mut (*var).val as *mut ::core::ffi::c_char,
                    );
                }
                phpdbg_globals.sigsegv_bailout = __orig_bailout_0;
            }
            _p_0 = _p_0.offset(1);
        }
    }
    zend_hash_destroy(&raw mut vars);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_vars(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    return phpdbg_print_symbols(0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_globals(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    return phpdbg_print_symbols(1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_literal(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut in_executor: bool = php_zend_type_core::value_is_nonzero(phpdbg_globals.in_execution as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
        && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null());
    if in_executor as ::core::ffi::c_int != 0 || php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
        let mut ops: *mut zend_op_array = if php_zend_type_core::value_is_nonzero(in_executor as ::core::ffi::c_int) {
            &raw mut (*(*executor_globals.current_execute_data).func).op_array
        } else {
            phpdbg_globals.ops
        };
        let mut literal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut count: ::core::ffi::c_int = (*ops).last_literal
            - 1 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present((*ops).function_name.is_null()) {
            if php_zend_type_core::ptr_is_present((*ops).scope.is_null()) {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Literal Constants in %s::%s() (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*ops).scope).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*ops).function_name).val as *mut ::core::ffi::c_char,
                    count,
                );
            } else {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Literal Constants in %s() (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ops).function_name).val as *mut ::core::ffi::c_char,
                    count,
                );
            }
        } else if php_zend_type_core::ptr_is_present((*ops).filename.is_null()) {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Literal Constants in %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ops).filename).val as *mut ::core::ffi::c_char,
                count,
            );
        } else {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Literal Constants @ %p (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                ops,
                count,
            );
        }
        while literal < (*ops).last_literal {
            if zval_get_type((*ops).literals.offset(literal as isize) as *mut zval)
                as ::core::ffi::c_int != IS_NULL
            {
                phpdbg_print(
                    P_WRITE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"|-------- C%u -------> [\0" as *const u8
                        as *const ::core::ffi::c_char,
                    literal,
                );
                zend_print_zval(
                    (*ops).literals.offset(literal as isize) as *mut zval,
                    0 as ::core::ffi::c_int,
                );
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"]\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            literal += 1;
        }
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_memory(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut used: size_t = 0;
    let mut real: size_t = 0;
    let mut peak_used: size_t = 0;
    let mut peak_real: size_t = 0;
    let mut orig_heap: *mut zend_mm_heap = ::core::ptr::null_mut::<zend_mm_heap>();
    let mut is_mm: bool = false;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_SIGNAL_HANDLER) {
        orig_heap = zend_mm_set_heap(phpdbg_original_heap_sigsafe_mem());
    }
    is_mm = is_zend_mm();
    if is_mm {
        used = zend_memory_usage(0 as ::core::ffi::c_int != 0);
        real = zend_memory_usage(1 as ::core::ffi::c_int != 0);
        peak_used = zend_memory_peak_usage(0 as ::core::ffi::c_int != 0);
        peak_real = zend_memory_peak_usage(1 as ::core::ffi::c_int != 0);
    }
    if php_zend_type_core::ptr_is_present(orig_heap.is_null()) {
        zend_mm_set_heap(orig_heap);
    }
    if is_mm {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Memory Manager Information\0" as *const u8 as *const ::core::ffi::c_char,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Current\0" as *const u8 as *const ::core::ffi::c_char,
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"|-------> Used:\t%.3f kB\0" as *const u8 as *const ::core::ffi::c_char,
            used.wrapping_div(1024 as size_t) as ::core::ffi::c_float
                as ::core::ffi::c_double,
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"|-------> Real:\t%.3f kB\0" as *const u8 as *const ::core::ffi::c_char,
            real.wrapping_div(1024 as size_t) as ::core::ffi::c_float
                as ::core::ffi::c_double,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Peak\0" as *const u8 as *const ::core::ffi::c_char,
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"|-------> Used:\t%.3f kB\0" as *const u8 as *const ::core::ffi::c_char,
            peak_used.wrapping_div(1024 as size_t) as ::core::ffi::c_float
                as ::core::ffi::c_double,
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"|-------> Real:\t%.3f kB\0" as *const u8 as *const ::core::ffi::c_char,
            peak_real.wrapping_div(1024 as size_t) as ::core::ffi::c_float
                as ::core::ffi::c_double,
        );
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Memory Manager Disabled!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn phpdbg_print_class_name(mut ce: *mut zend_class_entry) {
    let mut visibility: *const ::core::ffi::c_char = if (*ce).type_0
        as ::core::ffi::c_int == ZEND_USER_CLASS
    {
        b"User\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"Internal\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut type_0: *const ::core::ffi::c_char = if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t)
    {
        b"Interface\0" as *const u8 as *const ::core::ffi::c_char
    } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ABSTRACT as uint32_t) {
        b"Abstract Class\0" as *const u8 as *const ::core::ffi::c_char
    } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
        b"Enum\0" as *const u8 as *const ::core::ffi::c_char
    } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        b"Trait\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"Class\0" as *const u8 as *const ::core::ffi::c_char
    };
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s %s %.*s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
        visibility,
        type_0,
        (*(*ce).name).len as ::core::ffi::c_int,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut (*ce).function_table),
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_classes(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut classes: HashTable = _zend_array {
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
    };
    _zend_hash_init(&raw mut classes, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
    let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        let mut __ht: *const HashTable = executor_globals.class_table;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                ce = (*_z).value.ptr as *mut zend_class_entry;
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                    zend_hash_next_index_insert_ptr(
                        &raw mut classes,
                        ce as *mut ::core::ffi::c_void,
                    );
                }
            }
            _p = _p.offset(1);
        }
    } else {
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not all classes could be fetched, possibly invalid data source\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    phpdbg_globals.sigsegv_bailout = __orig_bailout;
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"User Classes (%d)\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut classes),
    );
    if php_zend_type_core::flags_are_clear(classes.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        let mut __ht_0: *const HashTable = &raw mut classes;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht_0).nNumUsed as isize);
        while _z_0 != _end_0 {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                ce = (*_z_0).value.ptr as *mut zend_class_entry;
                phpdbg_print_class_name(ce);
                if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
                    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
                        let mut pce: *mut zend_class_entry = (*ce).c2rust_unnamed.parent
                            as *mut zend_class_entry;
                        loop {
                            phpdbg_out_internal(
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"|-------- \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            phpdbg_print_class_name(pce);
                            pce = (*pce).c2rust_unnamed.parent as *mut zend_class_entry;
                            if php_zend_type_core::ptr_is_absent(pce.is_null()) {
                                break;
                            }
                        }
                    } else {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"|-------- User Class %s (not yet linked because declaration for parent was not encountered when declaring the class)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).c2rust_unnamed.parent_name).val
                                as *mut ::core::ffi::c_char,
                        );
                    }
                }
                if php_zend_type_core::ptr_is_present((*ce).info.user.filename.is_null()) {
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"|---- in %s on line %u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).info.user.filename).val
                            as *mut ::core::ffi::c_char,
                        (*ce).info.user.line_start,
                    );
                } else {
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"|---- no source code\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            _z_0 = _z_0.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    }
    zend_hash_destroy(&raw mut classes);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info_funcs(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut zf: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut functions: HashTable = _zend_array {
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
    };
    _zend_hash_init(
        &raw mut functions,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        let mut __ht: *const HashTable = executor_globals.function_table;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                zf = (*_z).value.ptr as *mut zend_function;
                if (*zf).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                    zend_hash_next_index_insert_ptr(
                        &raw mut functions,
                        zf as *mut ::core::ffi::c_void,
                    );
                }
            }
            _p = _p.offset(1);
        }
    } else {
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not all functions could be fetched, possibly invalid data source\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    phpdbg_globals.sigsegv_bailout = __orig_bailout;
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"User Functions (%d)\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut functions),
    );
    if php_zend_type_core::flags_are_clear(functions.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        let mut __ht_0: *const HashTable = &raw mut functions;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht_0).nNumUsed as isize);
        while _z_0 != _end_0 {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                zf = (*_z_0).value.ptr as *mut zend_function;
                let mut op_array: *mut zend_op_array = &raw mut (*zf).op_array;
                phpdbg_print(
                    P_WRITE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"|-------- %s\0" as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
                        &raw mut (*(*op_array).function_name).val
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                    } else {
                        b"{main}\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                if php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) {
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b" in %s on line %d\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*op_array).filename).val as *mut ::core::ffi::c_char,
                        (*op_array).line_start,
                    );
                } else {
                    phpdbg_print(
                        P_WRITELN as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b" (no source code)\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            _z_0 = _z_0.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    }
    zend_hash_destroy(&raw mut functions);
    return SUCCESS as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn run_static_initializers() {
    phpdbg_info_commands = [
        _phpdbg_command_t {
            name: b"break\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show breakpoints\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'b' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_break
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"files\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show included files\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'F' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_files
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"classes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show loaded classes\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'c' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_classes
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"funcs\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show loaded classes\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'f' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_funcs
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show last error\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'e' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_error
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"constants\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show user defined constants\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'd' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_constants
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"vars\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show active variables\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'v' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_vars
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"globals\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show superglobals\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'g' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_globals
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"literal\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show active literal constants\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'l' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_literal
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"memory\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show memory manager stats\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'm' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info_memory
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
